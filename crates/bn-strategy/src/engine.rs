use bn_core::{MarketEvent, MarketData};
use disruptor::Sequence;
use log::info;

pub struct StrategyEngine;

impl StrategyEngine {
    pub fn process_event(event: &MarketEvent, sequence: Sequence, _end_of_batch: bool) {
        match &event.data {
            MarketData::AggTrade(trade) => {
                 info!("Strategy processing [Seq: {}]: {} at {}", sequence, trade.symbol, trade.price);
            },
            MarketData::Kline(kline) => {
                 info!("Strategy processing [Seq: {}]: Kline {} {}", sequence, kline.symbol, kline.close);
            },
            _ => {}
        }
    }
}
