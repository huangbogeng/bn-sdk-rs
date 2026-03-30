use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MarketType {
    Spot,
    UsdFutures,  // USDT-M
    CoinFutures, // COIN-M
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AggTrade {
    pub symbol: String,
    pub price: f64,
    pub quantity: f64,
    pub timestamp: i64,
    pub is_buyer_maker: bool,
    pub market_type: Option<MarketType>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Kline {
    pub symbol: String,
    pub interval: String,
    pub open_time: i64,
    pub close_time: i64,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: f64,
    pub quote_asset_volume: f64,
    pub number_of_trades: i64,
    pub is_closed: bool,
    pub market_type: Option<MarketType>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SymbolInfo {
    pub symbol: String,
    pub base_asset: String,
    pub quote_asset: String,
    pub price_precision: i32,
    pub quantity_precision: i32,
    pub market_type: Option<MarketType>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MarketData {
    None,
    AggTrade(AggTrade),
    Kline(Kline),
    SymbolInfo(SymbolInfo),
}

impl Default for MarketData {
    fn default() -> Self {
        MarketData::None
    }
}

// The event type stored in the Disruptor ring buffer
// We use an enum to avoid Option<Box<...>> or similar,
// but since we want zero-allocation in steady state, we might pre-allocate?
// For simplicity in MVP extension, we use an enum that holds data.
// Note: If Kline/AggTrade are large, enum size is max(variants).
#[derive(Debug, Clone, Default)]
pub struct MarketEvent {
    pub data: MarketData,
}

// Implement factory for disruptor
impl MarketEvent {
    pub fn new() -> Self {
        Self::default()
    }
}
