// connectors/ai/mcp/server/tax_mcp/mod.rs
//
// Layer 19, Part 2: was an empty pre-scaffolded folder. Real: filters
// the live fee::registry by its real "taxation" category (confirmed by
// reading fee/'s actual formula registrations directly - not "tax", the
// real string used throughout is "taxation") - not a hand-curated tool
// list that can drift from what's actually registered.

use crate::registry::{list_tools_by_category, McpToolDescriptor};

pub fn tools() -> Vec<McpToolDescriptor> {
    list_tools_by_category("taxation")
}
