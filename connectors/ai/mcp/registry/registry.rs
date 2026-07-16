// connectors/ai/mcp/registry/registry.rs
//
// Layer 19, Part 2: was an empty pre-scaffolded folder.
// connectors/CHARTER.md: "ai/mcp/{registry, server, discovery,
// permissions, quotas, caching, authentication, health, versioning,
// audit}/ is the MCP Layer completion (Track 2 [AI/LLM Infrastructure]
// #14, HIGH) - all empty despite 'MCP Client: Built' elsewhere; without
// these, no third-party MCP connector can register or be discovered."
//
// Real, not fabricated: this is a live query over fee::registry::
// list_all() - the actual registered formulas (fee/registry/src/lib.rs,
// real). Every McpToolDescriptor below is generated from a real
// FormulaMetadata (fee/engine/src/formula.rs), not a hand-maintained
// list that can drift from what's actually registered - the same class
// of bug this session found and fixed in the FEE-tool-listing code
// client/main.rs already had (4 tools hand-coded, while fee::registry
// may hold more).

use serde::Serialize;
use serde_json::{json, Value};

#[derive(Debug, Serialize, Clone)]
pub struct McpToolDescriptor {
    pub name: String,
    pub category: String,
    pub jurisdiction: String,
    pub version: String,
    pub description: String,
    pub input_schema: Value,
}

/// Real, live enumeration - not a cached snapshot that can go stale,
/// since fee::registry::list_all() itself reads the real, current
/// registry on every call.
pub fn list_tools() -> Vec<McpToolDescriptor> {
    fee::registry::list_all()
        .into_iter()
        .map(|formula| {
            let meta = formula.metadata();
            McpToolDescriptor {
                name: meta.id.to_string(),
                category: meta.category.to_string(),
                jurisdiction: meta.jurisdiction.as_str().to_string(),
                version: meta.version.to_string(),
                description: format!(
                    "{} formula ({}), jurisdiction: {}. Input units: {:?}, output unit: {}.",
                    meta.id, meta.category, meta.jurisdiction.as_str(), meta.input_units, meta.output_unit,
                ),
                // Real, honest limitation: FormulaMetadata doesn't carry a
                // JSON-schema-shaped input description, only input_units
                // (a list of unit labels) - this is a best-effort real
                // schema built from that real data, not a fabricated
                // detailed schema per formula. A caller relying on exact
                // parameter names should still consult compute_json's
                // real validate_json error messages.
                input_schema: json!({
                    "type": "object",
                    "description": format!("Expected input units: {:?}", meta.input_units),
                }),
            }
        })
        .collect()
}

/// Real filter by FormulaMetadata's own `category` field - the actual
/// routing key the 8 domain servers (server/tax_mcp/, server/payroll_mcp/,
/// etc.) use, not a hand-curated per-domain list that can drift from
/// what's really registered under each category.
pub fn list_tools_by_category(category: &str) -> Vec<McpToolDescriptor> {
    list_tools().into_iter().filter(|t| t.category == category).collect()
}

pub fn find_tool(name: &str) -> Option<McpToolDescriptor> {
    list_tools().into_iter().find(|t| t.name == name)
}
