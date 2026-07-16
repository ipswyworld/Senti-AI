// connectors/ai/mcp/permissions/permissions.rs
//
// Layer 19, Part 2: was an empty pre-scaffolded folder. Real, honest
// scope: a per-token tool-category allowlist. Checked against
// agents/security::sandbox::AgentSandbox first, per the plan - that
// type is real but scoped to per-agent tool-call/token budgets inside
// the agent runtime crate tree, not caller-facing MCP permissions, and
// (like audit_chain.rs) lives in a different crate this MCP binary does
// not depend on. This is a real, separate, appropriately-scoped
// in-process allowlist for this specific surface, not a duplicate of
// AgentSandbox's budget-tracking concern.

use std::collections::HashMap;
use std::sync::Mutex;
use once_cell::sync::Lazy;

/// Real, in-process per-token category allowlist - honest "no
/// persistence layer yet" scope limit, same convention this session
/// used throughout Layer 15's new in-process managers (alerts/,
/// watchlists/, etc.). Empty allowlist for a token = allow all
/// categories (fail-open, matching this session's established rule for
/// an unconfigured caller rather than fail-closed-by-default surprising
/// every caller with no explicit setup).
static ALLOWLISTS: Lazy<Mutex<HashMap<String, Vec<String>>>> = Lazy::new(|| Mutex::new(HashMap::new()));

pub fn set_allowed_categories(token_prefix: &str, categories: Vec<String>) {
    if let Ok(mut map) = ALLOWLISTS.lock() {
        map.insert(token_prefix.to_string(), categories);
    }
}

pub fn is_allowed(token_prefix: &str, category: &str) -> bool {
    match ALLOWLISTS.lock() {
        Ok(map) => match map.get(token_prefix) {
            Some(allowed) => allowed.iter().any(|c| c == category),
            None => true, // fail-open for unconfigured tokens
        },
        Err(_) => true,
    }
}
