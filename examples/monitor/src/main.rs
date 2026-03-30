use bn_core::{AggTrade, Kline, MarketData, MarketEvent, MarketType};
use bn_market::{start_market_producer, MarketPublisher, Subscription};
use disruptor::{build_multi_producer, BusySpin, Producer, Sequence};
use log::info;
use std::thread;
use std::time::Duration;

// Generic wrapper to adapt Disruptor Producer to MarketPublisher trait
// We use Clone because MultiProducer is clonable and we need to pass it to multiple threads.
#[derive(Clone)]
struct DisruptorPublisher<P>(P);

impl<P> MarketPublisher for DisruptorPublisher<P>
where
    P: Producer<MarketEvent> + Send + 'static,
{
    fn publish_agg_trade(&mut self, trade: AggTrade) {
        self.0.publish(|e| {
            e.data = MarketData::AggTrade(trade);
        });
    }

    fn publish_kline(&mut self, kline: Kline) {
        self.0.publish(|e| {
            e.data = MarketData::Kline(kline);
        });
    }
}

fn main() {
    // Initialize logger
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    info!("Starting Binance Market Data Subscriber Example");
    info!("------------------------------------------------");
    info!("This example demonstrates:");
    info!("1. Subscribing to Spot and Futures markets simultaneously");
    info!("2. Using LMAX Disruptor for high-performance event processing");
    info!("3. Handling AggTrade and Kline events");
    info!("------------------------------------------------");

    // Define the event factory for Disruptor
    let factory = || MarketEvent::default();

    // Define the processor (consumer)
    // This runs on a dedicated thread managed by Disruptor
    let processor = |e: &MarketEvent, sequence: Sequence, _end_of_batch: bool| {
        match &e.data {
            MarketData::AggTrade(t) => {
                 // For high-frequency logs, you might want to throttle or buffer
                 info!(
                    "Seq: {} | [{:?}] Trade {} Price: {} Qty: {}",
                    sequence,
                    t.market_type.unwrap_or(MarketType::Spot),
                    t.symbol,
                    t.price,
                    t.quantity
                );
            },
            MarketData::Kline(k) => {
                 info!(
                    "Seq: {} | [{:?}] Kline {} {} Open: {} Close: {}",
                    sequence,
                    k.market_type.unwrap_or(MarketType::Spot),
                    k.symbol,
                    k.interval,
                    k.open,
                    k.close
                );
            },
            _ => {
                // Ignore other events
            }
        }
    };

    // Build the Disruptor with MultiProducer
    // Size must be power of 2
    let size = 8192;
    let producer = build_multi_producer(size, factory, BusySpin)
        .handle_events_with(processor)
        .build();

    // ---------------------------------------------------------
    // 1. Start Spot Market Producer
    // ---------------------------------------------------------
    let spot_producer = DisruptorPublisher(producer.clone());
    let spot_subs = vec![
        Subscription::AggTrade("BTCUSDT".to_string()),
        Subscription::Kline("ETHUSDT".to_string(), "1m".to_string())
    ];
    
    info!("Launching Spot Market Producer...");
    start_market_producer(spot_producer, spot_subs, MarketType::Spot);

    // ---------------------------------------------------------
    // 2. Start USDT-M Futures Market Producer
    // ---------------------------------------------------------
    let futures_producer = DisruptorPublisher(producer.clone());
    let futures_subs = vec![
        Subscription::AggTrade("BTCUSDT".to_string())
    ];

    info!("Launching Futures Market Producer...");
    start_market_producer(futures_producer, futures_subs, MarketType::UsdFutures);

    // Keep main thread alive
    loop {
        thread::sleep(Duration::from_secs(1));
    }
}