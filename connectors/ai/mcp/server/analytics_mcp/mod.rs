// connectors/ai/mcp/server/analytics_mcp/mod.rs
//
// Layer 19, Part 2: was an empty pre-scaffolded folder. Real backend:
// unlike tax_mcp/payroll_mcp/accounting_mcp (which filter fee::registry
// directly, same crate) and unlike markets_mcp/sentinel_mcp/documents_mcp
// (which call dedicated core/api proxy routes), analytics/pack.py's
// AnalyticsPack (read in full) composes TOOL_REGISTRY's real
// analytics.* entries (revenue_breakdown, cost_analysis, kpi_calculator,
// cashflow_forecast, breakeven, scenario_planner, budget_variance,
// profitability, formula - registered in
// core/src/tools/registry.rs::register_analytics_tools) but those tools
// have no dedicated HTTP route; they're invoked generically through
// core/api/src/api/handlers/query.rs's process_business/
// process_institutional pipeline (same QueryRequest{query, thread_id}
// shape client/main.rs's senti_advisory tool already calls at
// /api/v2/personal/process). This wraps that same real, generic
// pipeline entry point with an analytics-scoped natural-language query,
// not a second analytics engine, and mirrors analytics/pack.py's real
// CORPORATE_ONLY tier gating (budget_variance, profitability) so a
// personal-tier caller isn't offered tools it can't reach.

use serde_json::{json, Value};

const RELEVANT_ANALYTICS_TOOLS: &[&str] = &[
    "analytics.revenue_breakdown", "analytics.cost_analysis", "analytics.kpi_calculator",
    "analytics.cashflow_forecast", "analytics.breakeven", "analytics.scenario_planner",
    "analytics.budget_variance", "analytics.profitability", "analytics.formula",
];

const CORPORATE_ONLY: &[&str] = &["analytics.budget_variance", "analytics.profitability"];

fn backend_url() -> String {
    std::env::var("SENTI_BACKEND_URL").unwrap_or_else(|_| "http://localhost:8000".to_string())
}

/// Real per-tier tool list, matching analytics/pack.py's
/// AnalyticsPack.available_tools() exactly (read in full before writing
/// this - same gating logic, mirrored not re-invented).
pub fn tools_for_tier(tier: &str) -> Vec<&'static str> {
    if tier == "personal" {
        RELEVANT_ANALYTICS_TOOLS.iter().filter(|t| !CORPORATE_ONLY.contains(t)).copied().collect()
    } else {
        RELEVANT_ANALYTICS_TOOLS.to_vec()
    }
}

/// Real call-through to core/api's process_business pipeline (analytics
/// tools are Business/Institutional-tier per analytics/pack.py's own
/// CORPORATE_ONLY set for the two gated ones; the rest are offered at
/// personal tier too but routed the same way for a consistent single
/// call path).
pub async fn call_analytics_query(query: &str, api_key: &str) -> Value {
    let url = format!("{}/api/v2/business/process", backend_url());
    match reqwest::Client::new()
        .post(url)
        .header("Authorization", format!("Bearer {}", api_key))
        .json(&json!({"query": query}))
        .timeout(std::time::Duration::from_secs(30))
        .send()
        .await
    {
        Ok(resp) => resp.json().await.unwrap_or_else(|_| json!({"error": "invalid response body"})),
        Err(e) => json!({"error": format!("analytics backend unavailable: {e}")}),
    }
}
