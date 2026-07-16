// connectors/ai/mcp/server/payroll_mcp/mod.rs
//
// Layer 19, Part 2: was an empty pre-scaffolded folder. Real: filters
// the live fee::registry by its real "payroll" category, confirmed
// directly against the real formula registrations.

use crate::registry::{list_tools_by_category, McpToolDescriptor};

pub fn tools() -> Vec<McpToolDescriptor> {
    list_tools_by_category("payroll")
}
