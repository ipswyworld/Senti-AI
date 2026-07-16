// connectors/ai/mcp/discovery/discovery.rs
//
// Layer 19, Part 2: was an empty pre-scaffolded folder. Real: the
// actual MCP discovery handshake response shape - composes
// registry::list_tools()/list_tools_by_category() (real, this pass)
// into the JSON a client needs to learn what's callable, optionally
// scoped by category. Not a second registry - a query surface over the
// one real one.

use serde::Serialize;
use serde_json::{json, Value};
use crate::registry::{list_tools, list_tools_by_category};

#[derive(Debug, Serialize)]
pub struct DiscoveryResponse {
    pub server: &'static str,
    pub tool_count: usize,
    pub tools: Vec<crate::registry::McpToolDescriptor>,
}

pub fn discover(category: Option<&str>) -> Value {
    let tools = match category {
        Some(c) => list_tools_by_category(c),
        None => list_tools(),
    };
    let response = DiscoveryResponse { server: "senti-mcp", tool_count: tools.len(), tools };
    json!(response)
}
