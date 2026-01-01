use crate::state::SharedState;
use crate::types::FullPayload;
use futures_util::{SinkExt, StreamExt};
use serde_json::json;
use tokio_tungstenite::{connect_async, tungstenite::Message};

const WS_URL: &str = "wss://ws-live-data.polymarket.com";

pub async fn run(state: SharedState) -> anyhow::Result<()> {
    let (ws_stream, _) = connect_async(WS_URL).await?;
    let (mut write, mut read) = ws_stream.split();

    let sub_req = json!({
        "action": "subscribe",
        "subscriptions": [{
            "topic": "activity",
            "type": "trades"
        }]
    });
    write.send(Message::Text(sub_req.to_string().into())).await?;

    while let Some(msg) = read.next().await {
        if let Ok(msg) = msg {
            if let Ok(text) = msg.into_text() {
                process_message(&state, &text);
            }
        }
    }

    Ok(())
}

fn process_message(state: &SharedState, text: &str) {
    if let Ok(full_payload) = serde_json::from_str::<FullPayload>(text) {
        let payload = full_payload.payload;
        let trade_value = payload.trade_value();
        let mut state = state.lock().unwrap();

        state.add_trade(payload.condition_id, payload.title, trade_value);
    }
}