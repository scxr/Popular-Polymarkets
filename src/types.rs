use serde::Deserialize;

#[derive(Debug, Clone)]
pub struct MarketData {
    pub name: String,
    pub volume: f64,
    pub history: Vec<(f64, f64)>,
    pub last_trade: f64,
}

impl MarketData {
    pub fn new(name: String) -> Self {
        Self {
            name,
            volume: 0.0,
            history: Vec::new(),
            last_trade: 0.0,
        }
    }

    pub fn add_trade(&mut self, tick: f64, trade_value: f64) {
        self.history.push((tick, self.volume));
        self.volume += trade_value;
        self.last_trade = trade_value;
        self.history.push((tick, self.volume));

        self.trim_history();
    }

    pub fn extend_to_tick(&mut self, tick: f64) {
        if let Some(&(last_tick, last_volume)) = self.history.last() {
            if last_tick < tick {
                self.history.push((tick, last_volume));
            }
        }
        self.trim_history();
    }

    fn trim_history(&mut self) {
        const MAX_HISTORY: usize = 500;
        if self.history.len() > MAX_HISTORY {
            self.history.remove(0);
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Payload {
    pub condition_id: String,
    pub title: String,
    pub price: f64,
    pub size: f64,
    pub side: String,
    pub outcome: String,
}

impl Payload {
    pub fn trade_value(&self) -> f64 {
        self.size * self.price
    }
}

#[derive(Debug, Deserialize)]
pub struct FullPayload {
    pub payload: Payload,
}