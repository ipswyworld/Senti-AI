// connectors/ai/mcp/server/sentinel_mcp/mod.rs
//
// Layer 19, Part 2: was an empty pre-scaffolded folder. Real backend:
// core/api/src/sentinel_operations.rs (task #69/#145, real) - already
// registered in core/api/src/api/routes.rs at /api/v2/sentinel/alerts
// (GET list_open_alerts / POST create_alert), /api/v2/sentinel/alerts/:id
// (PATCH update_alert), /api/v2/sentinel/playbooks/start (POST
// start_playbook_run), /api/v2/sentinel/playbooks/runs/:id/advance
// (POST advance_playbook_step). Same reqwest call-through convention
// as markets_mcp/mod.rs and client/main.rs's senti_advisory tool - not
// a second alerting/playbook engine.

use serde_json::{json, Value};

fn backend_url() -> String {
    std::env::var("SENTI_BACKEND_URL").unwrap_or_else(|_| "http://localhost:8000".to_string())
}

pub fn tools() -> Vec<Value> {
    vec![
        json!({"name": "sentinel_list_alerts", "path": "/api/v2/sentinel/alerts", "method": "GET"}),
        json!({"name": "sentinel_create_alert", "path": "/api/v2/sentinel/alerts", "method": "POST"}),
        json!({"name": "sentinel_update_alert", "path": "/api/v2/sentinel/alerts/:alert_id", "method": "PATCH"}),
        json!({"name": "sentinel_start_playbook", "path": "/api/v2/sentinel/playbooks/start", "method": "POST"}),
        json!({"name": "sentinel_advance_playbook", "path": "/api/v2/sentinel/playbooks/runs/:run_id/advance", "method": "POST"}),
    ]
}

pub async fn call_list_alerts(api_key: &str) -> Value {
    let url = format!("{}/api/v2/sentinel/alerts", backend_url());
    match reqwest::Client::new()
        .get(url)
        .header("Authorization", format!("Bearer {}", api_key))
        .timeout(std::time::Duration::from_secs(30))
        .send()
        .await
    {
        Ok(resp) => resp.json().await.unwrap_or_else(|_| json!({"error": "invalid response body"})),
        Err(e) => json!({"error": format!("sentinel backend unavailable: {e}")}),
    }
}
