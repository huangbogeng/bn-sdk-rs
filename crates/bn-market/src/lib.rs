use bn_core::{AggTrade, Kline, MarketType};
use bn_network::connect_ws;
use log::{error, info, warn};
use serde_json::Value;
use std::thread;
use std::time::Duration;
use tungstenite::Message;

pub trait MarketPublisher: Send + 'static {
    fn publish_agg_trade(&mut self, trade: AggTrade);
    fn publish_kline(&mut self, kline: Kline);
}

// Subscription configuration
pub enum Subscription {
    AggTrade(String), // symbol
    Kline(String, String), // symbol, interval (e.g., "1m")
}

impl Subscription {
    fn to_stream_name(&self) -> String {
        match self {
            Subscription::AggTrade(s) => format!("{}@aggTrade", s.to_lowercase()),
            Subscription::Kline(s, i) => format!("{}@kline_{}", s.to_lowercase(), i),
        }
    }
}

pub fn start_market_producer<P>(mut publisher: P, subscriptions: Vec<Subscription>, market_type: MarketType)
where
    P: MarketPublisher,
{
    thread::spawn(move || {
        let base_url = match market_type {
            MarketType::Spot => "wss://stream.binance.com:9443/stream?streams=",
            MarketType::UsdFutures => "wss://fstream.binance.com/stream?streams=",
            MarketType::CoinFutures => "wss://dstream.binance.com/stream?streams=",
        };

        let streams = subscriptions
            .iter()
            .map(|s| s.to_stream_name())
            .collect::<Vec<_>>()
            .join("/");
        let url_str = format!("{}{}", base_url, streams);

        info!("Connecting to {} ({:?})", url_str, market_type);

        loop {
            // Use bn-network to handle connection (Proxy, TLS, etc.)
            match connect_ws(&url_str) {
                Ok((mut socket, response)) => {
                    info!("Connected to Binance WS: {}", url_str);
                    info!("HTTP status: {}", response.status());

                    loop {
                        match socket.read() {
                            Ok(msg) => {
                                if msg.is_text() {
                                    let text = msg.to_text().unwrap();
                                    if let Ok(v) = serde_json::from_str::<Value>(text) {
                                        let data = if v.get("stream").is_some() {
                                            v.get("data")
                                        } else {
                                            Some(&v)
                                        };

                                        if let Some(d) = data {
                                            let event_type = d.get("e").and_then(|e| e.as_str());
                                            
                                            match event_type {
                                                Some("aggTrade") => {
                                                    if let (Some(s), Some(p), Some(q), Some(t), Some(m)) = (
                                                        d.get("s").and_then(|v| v.as_str()),
                                                        d.get("p").and_then(|v| v.as_str()),
                                                        d.get("q").and_then(|v| v.as_str()),
                                                        d.get("T").and_then(|v| v.as_i64()),
                                                        d.get("m").and_then(|v| v.as_bool())
                                                    ) {
                                                        let price = p.parse::<f64>().unwrap_or(0.0);
                                                        let qty = q.parse::<f64>().unwrap_or(0.0);
                                                        
                                                        let trade = AggTrade {
                                                            symbol: s.to_string(),
                                                            price,
                                                            quantity: qty,
                                                            timestamp: t,
                                                            is_buyer_maker: m,
                                                            market_type: Some(market_type),
                                                        };
                                                        publisher.publish_agg_trade(trade);
                                                    }
                                                },
                                                Some("kline") => {
                                                     if let (Some(s), Some(k)) = (
                                                        d.get("s").and_then(|v| v.as_str()),
                                                        d.get("k")
                                                     ) {
                                                         if let (Some(t), Some(close_time), Some(_s_sym), Some(i), Some(o), Some(c), Some(h), Some(l), Some(v), Some(n), Some(x), Some(q)) = (
                                                             k.get("t").and_then(|v| v.as_i64()),
                                                             k.get("T").and_then(|v| v.as_i64()),
                                                             k.get("s").and_then(|v| v.as_str()),
                                                             k.get("i").and_then(|v| v.as_str()),
                                                             k.get("o").and_then(|v| v.as_str()),
                                                             k.get("c").and_then(|v| v.as_str()),
                                                             k.get("h").and_then(|v| v.as_str()),
                                                             k.get("l").and_then(|v| v.as_str()),
                                                             k.get("v").and_then(|v| v.as_str()),
                                                             k.get("n").and_then(|v| v.as_i64()),
                                                             k.get("x").and_then(|v| v.as_bool()),
                                                             k.get("q").and_then(|v| v.as_str())
                                                         ) {
                                                             let kline = Kline {
                                                                 symbol: s.to_string(),
                                                                 interval: i.to_string(),
                                                                 open_time: t,
                                                                 close_time,
                                                                 open: o.parse().unwrap_or(0.0),
                                                                 high: h.parse().unwrap_or(0.0),
                                                                 low: l.parse().unwrap_or(0.0),
                                                                 close: c.parse().unwrap_or(0.0),
                                                                 volume: v.parse().unwrap_or(0.0),
                                                                 quote_asset_volume: q.parse().unwrap_or(0.0),
                                                                 number_of_trades: n,
                                                                 is_closed: x,
                                                                 market_type: Some(market_type),
                                                             };
                                                             publisher.publish_kline(kline);
                                                         }
                                                     }
                                                },
                                                _ => {}
                                            }
                                        }
                                    }
                                } else if msg.is_ping() {
                                    let _ = socket.send(Message::Pong(msg.into_data()));
                                } else if msg.is_close() {
                                    break;
                                }
                            }
                            Err(e) => {
                                error!("WS Error: {}", e);
                                break;
                            }
                        }
                    }
                }
                Err(e) => {
                    error!("Connection failed: {}", e);
                    thread::sleep(Duration::from_secs(5));
                }
            }
            warn!("Reconnecting in 1s...");
            thread::sleep(Duration::from_secs(1));
        }
    });
}
