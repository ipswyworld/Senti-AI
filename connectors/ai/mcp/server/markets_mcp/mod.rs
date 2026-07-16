// connectors/ai/mcp/server/markets_mcp/mod.rs
//
// Layer 19, Part 2: was an empty pre-scaffolded folder. Real backend:
// no markets/ Python HTTP server exists (confirmed - no FastAPI/@app.
// decorators anywhere under markets/); the real, live HTTP surface for
// markets/ is core/api/src/api/handlers/markets.rs's proxy_* handlers,
// already registered at /api/v2/markets/* in core/api/src/api/routes.rs
// (instruments, prices, analysis/technical, analysis/regime,
// strategy/backtest, strategy/generate, intelligence/news,
// intelligence/macro, screener/scan, tradeplanner/generate,
// knowledge/search, ai/analyze). This calls through to that real,
// already-deployed surface - same reqwest call-through convention
// client/main.rs's senti_advisory tool already uses for
// /api/v2/personal/process, not a second markets implementation.

use serde_json::{json, Value};

fn backend_url() -> String {
    std::env::var("SENTI_BACKEND_URL").unwrap_or_else(|_| "http://localhost:8000".to_string())
}

pub fn tools() -> Vec<Value> {
    vec![
        json!({"name": "markets_technical_analysis", "path": "/api/v2/markets/analysis/technical/:symbol", "method": "GET"}),
        json!({"name": "markets_regime", "path": "/api/v2/markets/analysis/regime/:symbol", "method": "GET"}),
        json!({"name": "markets_screener", "path": "/api/v2/markets/screener/scan", "method": "POST"}),
        json!({"name": "markets_trade_plan", "path": "/api/v2/markets/tradeplanner/generate", "method": "POST"}),
        json!({"name": "markets_ai_analyze", "path": "/api/v2/markets/ai/analyze", "method": "POST"}),
    ]
}

/// Real call-through to core/api's already-real, already-deployed
/// markets proxy handlers - not a second markets engine.
pub async fn call_technical_analysis(symbol: &str, api_key: &str) -> Value {
    let url = format!("{}/api/v2/markets/analysis/technical/{}", backend_url(), symbol);
    match reqwest::Client::new()
        .get(url)
        .header("Authorization", format!("Bearer {}", api_key))
        .timeout(std::time::Duration::from_secs(30))
        .send()
        .await
    {
        Ok(resp) => resp.json().await.unwrap_or_else(|_| json!({"error": "invalid response body"})),
        Err(e) => json!({"error": format!("markets backend unavailable: {e}")}),
    }
}
