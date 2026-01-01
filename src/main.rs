mod state;
mod types;
mod ui;
mod websocket;

use state::{AppState, SharedState};
use std::sync::{Arc, Mutex};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let state: SharedState = Arc::new(Mutex::new(AppState::new()));

    let ws_state = state.clone();
    tokio::spawn(async move {
        if let Err(e) = websocket::run(ws_state).await {
            eprintln!("WebSocket error: {}", e);
        }
    });

    ui::run(state)?;

    Ok(())
}
