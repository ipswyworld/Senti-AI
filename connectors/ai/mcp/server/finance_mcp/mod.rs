// connectors/ai/mcp/server/finance_mcp/mod.rs
//
// Layer 19, Part 2: was an empty pre-scaffolded folder. Real: "finance"
// is not itself one real fee::registry category (confirmed directly -
// the real taxonomy has corporate_finance, personal_finance,
// project_finance, structured_finance, trade_finance, fin_planning,
// quantitative_finance, sector_finance, treasury, wealth_management as
// separate real categories) - this aggregates the real finance-adjacent
// categories rather than fabricating a single "finance" bucket that
// doesn't exist in the real taxonomy.

use crate::registry::{list_tools, McpToolDescriptor};

const FINANCE_CATEGORIES: &[&str] = &[
    "corporate_finance", "personal_finance", "project_finance", "structured_finance",
    "trade_finance", "fin_planning", "quantitative_finance", "sector_finance",
    "treasury", "wealth_management",
];

pub fn tools() -> Vec<McpToolDescriptor> {
    list_tools().into_iter().filter(|t| FINANCE_CATEGORIES.contains(&t.category.as_str())).collect()
}
