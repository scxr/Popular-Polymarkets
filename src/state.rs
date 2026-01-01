use crate::types::MarketData;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

pub type SharedState = Arc<Mutex<AppState>>;

pub struct AppState {
    pub markets: HashMap<String, MarketData>,
    pub tick: f64,
    pub total_volume: f64,
    pub trade_count: u64,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            markets: HashMap::new(),
            tick: 0.0,
            total_volume: 0.0,
            trade_count: 0,
        }
    }

    pub fn increment_tick(&mut self) {
        self.tick += 1.0;
    }

    pub fn add_trade(&mut self, condition_id: String, title: String, trade_value: f64) {
        self.total_volume += trade_value;
        self.trade_count += 1;

        let tick = self.tick;
        let market = self
            .markets
            .entry(condition_id)
            .or_insert_with(|| MarketData::new(title));

        market.add_trade(tick, trade_value);
    }

    pub fn extend_all_markets_to_current_tick(&mut self) {
        let tick = self.tick;
        for market in self.markets.values_mut() {
            market.extend_to_tick(tick);
        }
    }

    pub fn top_markets(&self, count: usize) -> Vec<MarketData> {
        let mut markets: Vec<_> = self.markets.values().cloned().collect();
        markets.sort_by(|a, b| b.volume.partial_cmp(&a.volume).unwrap());
        markets.truncate(count);
        markets
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}