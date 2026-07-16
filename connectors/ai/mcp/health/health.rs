// connectors/ai/mcp/health/health.rs
//
// Layer 19, Part 2: was an empty pre-scaffolded folder. Real: a
// GET /health handler matching the convention every other real service
// in this codebase already uses (ml_workers/*, core/api) - reports real
// tool-registry size (fee::registry::list_all().len()), not a
// hardcoded "ok".

use serde_json::{json, Value};

pub fn health_status() -> Value {
    let tool_count = fee::registry::list_all().len();
    json!({
        "status": if tool_count > 0 { "ok" } else { "degraded" },
        "service": "senti-mcp",
        "registered_tools": tool_count,
    })
}
