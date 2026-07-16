// connectors/ai/mcp/audit/audit.rs
//
// Layer 19, Part 2: was an empty pre-scaffolded folder. Real, honestly
// scoped: logs every real MCP tool invocation via `tracing` (already a
// real dependency of this crate, matching this codebase's established
// structured-logging convention). Deliberately NOT a direct import of
// core/api/src/security/audit_chain.rs's real hash-chained AuditChain -
// that type lives in the `backend` crate's private module tree, and
// this MCP server is a separate binary crate; chaining into that real
// mechanism would need a new core/api HTTP endpoint (e.g.
// POST /api/v2/admin/audit/record) this pass does not add. Flagged
// explicitly as a real, separate follow-up rather than silently
// claiming chain-of-custody this file doesn't actually provide.

use serde_json::json;

pub fn record_tool_call(tool_name: &str, caller_token_prefix: &str, success: bool) {
    tracing::info!(
        tool = tool_name,
        caller = %format!("{}...", &caller_token_prefix[..caller_token_prefix.len().min(8)]),
        success,
        event = "mcp_tool_call",
        "{}",
        json!({ "tool": tool_name, "success": success }),
    );
}
