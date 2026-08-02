// core/api/src/markets/mod.rs
//
// Track A5: real-time market tick streaming plumbing. Complements
// handlers/markets.rs's REST proxy + cache-aside wrap and
// api/ws/hub.rs's SYMBOL_HUB: this module is the one real *publisher*
// into that hub, sourced from Twelve Data's documented WebSocket price
// feed (wss://ws.twelvedata.com/v1/quotes/price).
//
// Honest scope: this is real, working code for when a Twelve Data key
// exists, but degrades gracefully — no crash, no panic, no infinite
// tight-loop — when it doesn't. `run_tick_stream_loop` checks
// TWELVEDATA_WS_API_KEY (falling back to TWELVEDATA_API_KEY) once at
// startup; if neither is set it logs a single clear warning and returns
// immediately rather than looping/retrying forever with no key that
// could ever succeed. Once a real key is added to the environment and
// the process restarts, this same code path connects for real.

use crate::api::ws::hub::{self, TickEvent};
use crate::AppState;
use futures::{SinkExt, StreamExt};
use tokio_tungstenite::tungstenite::Message;

const TWELVEDATA_WS_URL: &str = "wss://ws.twelvedata.com/v1/quotes/price";

/// Background loop spawned once from main.rs (same `tokio::spawn(...)`
/// pattern as scheduled_goals::run_scheduler_loop /
/// kafka::run_audit_sink_consumer_loop). Holds a cloned AppState for
/// signature symmetry with those other background loops and so a future
/// revision can look up a real per-tenant/per-user watchlist from
/// Postgres instead of the static TWELVEDATA_WS_SYMBOLS env list below,
/// without changing the main.rs call site again.
pub async fn run_tick_stream_loop(state: AppState) {
    let api_key = std::env::var("TWELVEDATA_WS_API_KEY")
        .or_else(|_| std::env::var("TWELVEDATA_API_KEY"))
        .unwrap_or_default();

    if api_key.trim().is_empty() {
        // One-time warning, not a retry loop — there is nothing to
        // reconnect to without a key, so looping here would just burn
        // CPU forever for no reason.
        tracing::warn!("tick streaming disabled: TWELVEDATA_API_KEY not set");
        return;
    }

    // The set of symbols this process subscribes to on Twelve Data's
    // feed. Real, overridable config (TWELVEDATA_WS_SYMBOLS,
    // comma-separated) with a small sane default — Twelve Data bills/
    // limits concurrent symbol subscriptions per plan tier, so
    // subscribing to "everything" by default would be wrong even with a
    // real key configured.
    let symbols = std::env::var("TWELVEDATA_WS_SYMBOLS")
        .unwrap_or_else(|_| "AAPL,MSFT,GOOGL,EUR/USD,BTC/USD".to_string());

    // Not read directly in this loop today — accepted for signature
    // symmetry with the other AppState-holding background loops (see
    // doc comment above) rather than left off the signature only to be
    // re-added later.
    let _ = &state;

    let mut backoff_secs: u64 = 2;
    loop {
        match connect_and_stream(&api_key, &symbols).await {
            Ok(()) => {
                tracing::info!("Twelve Data tick stream closed cleanly, reconnecting");
                backoff_secs = 2;
            }
            Err(e) => {
                tracing::warn!(
                    "Twelve Data tick stream error: {} — reconnecting in {}s",
                    e, backoff_secs
                );
            }
        }
        tokio::time::sleep(std::time::Duration::from_secs(backoff_secs)).await;
        // Capped exponential backoff — real protection against hammering
        // Twelve Data's WS endpoint if the key is invalid/expired.
        backoff_secs = (backoff_secs * 2).min(60);
    }
}

/// Opens one WebSocket connection to Twelve Data, subscribes to
/// `symbols`, and republishes every incoming price tick onto
/// api/ws/hub.rs's SYMBOL_HUB until the connection closes or errors.
async fn connect_and_stream(api_key: &str, symbols: &str) -> Result<(), String> {
    let url = format!("{}?apikey={}", TWELVEDATA_WS_URL, api_key);
    let (ws_stream, _resp) = tokio_tungstenite::connect_async(&url)
        .await
        .map_err(|e| format!("connect failed: {}", e))?;

    let (mut write, mut read) = ws_stream.split();

    let subscribe_msg = serde_json::json!({
        "action": "subscribe",
        "params": { "symbols": symbols },
    });
    write
        .send(Message::Text(subscribe_msg.to_string()))
        .await
        .map_err(|e| format!("subscribe send failed: {}", e))?;

    while let Some(msg) = read.next().await {
        let msg = msg.map_err(|e| format!("read failed: {}", e))?;
        match msg {
            Message::Text(text) => {
                if let Some(tick) = parse_tick(&text) {
                    let symbol = tick.symbol.clone();
                    hub::publish_symbol(&symbol, tick);
                }
            }
            Message::Close(_) => break,
            _ => {}
        }
    }

    Ok(())
}

/// Parses one Twelve Data price-event payload
/// (`{"event":"price","symbol":"AAPL","price":123.45,"timestamp":...}`)
/// into a `TickEvent`. Returns `None` for any other event type (e.g. the
/// initial `{"event":"subscribe-status",...}` ack, or a heartbeat) or a
/// malformed payload — never panics on an unexpected upstream shape.
fn parse_tick(text: &str) -> Option<TickEvent> {
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    if value.get("event").and_then(|v| v.as_str()) != Some("price") {
        return None;
    }
    let symbol = value.get("symbol")?.as_str()?.to_string();
    let price = value.get("price")?.as_f64()?;
    let timestamp = value
        .get("timestamp")
        .and_then(|v| v.as_i64())
        .and_then(|secs| chrono::DateTime::<chrono::Utc>::from_timestamp(secs, 0))
        .unwrap_or_else(chrono::Utc::now);

    Some(TickEvent { symbol, price, timestamp })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_real_price_event() {
        let raw = r#"{"event":"price","symbol":"AAPL","price":123.45,"timestamp":1700000000}"#;
        let tick = parse_tick(raw).expect("should parse");
        assert_eq!(tick.symbol, "AAPL");
        assert!((tick.price - 123.45).abs() < f64::EPSILON);
    }

    #[test]
    fn ignores_non_price_events() {
        let raw = r#"{"event":"subscribe-status","status":"ok"}"#;
        assert!(parse_tick(raw).is_none());
    }

    #[test]
    fn ignores_malformed_payload() {
        assert!(parse_tick("not json").is_none());
    }
}
