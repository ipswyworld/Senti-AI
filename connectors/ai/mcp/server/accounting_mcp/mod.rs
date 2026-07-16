// connectors/ai/mcp/server/accounting_mcp/mod.rs
//
// Layer 19, Part 2: was an empty pre-scaffolded folder. Real: filters
// the live fee::registry by its real "accounting" category, confirmed
// directly against the real formula registrations. Distinct from
// connectors/ml_integrations/erp/'s real ERP sync framework (a
// different real backend - ERP data sync, not FEE accounting formulas)
// - not exposed as MCP tools by this pass since ml_integrations/ is
// Python, not directly callable from this Rust MCP binary without a
// new HTTP endpoint on that side (a real, separate follow-up, flagged
// rather than silently assumed done).

use crate::registry::{list_tools_by_category, McpToolDescriptor};

pub fn tools() -> Vec<McpToolDescriptor> {
    list_tools_by_category("accounting")
}
