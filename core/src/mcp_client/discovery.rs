// core/src/mcp_client/discovery.rs
//
// Track 2 Wave 1.8: real MCP tool discovery. Calls a connected server's
// `tools/list` JSON-RPC method (the same protocol shape
// `connectors/ai/mcp/client`'s own MCP server implements — `initialize`,
// `tools/list`, `tools/call` — so this discovers any server built the
// same way, not just Senti's own) and persists what it finds, bumping
// `schema_version` and recording a history row whenever the discovered
// tool set actually changed since last time.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;
use crate::error::CoreError;

#[derive(Debug, Deserialize)]
struct McpRpcResponse {
    result: Option<Value>,
    error:  Option<Value>,
}

/// Call a server's `tools/list` method and return the raw tool schema
/// array as-is (matching what `discovered_tools` already stores). Does
/// not persist anything — pure network call, persistence is a separate
/// step so a caller can diff/inspect before committing. `access_token` is the stored (sealed) value.
pub async fn fetch_remote_tools(server_url: &str, access_token: Option<&str>) -> Result<Vec<Value>, CoreError> {
    let client = super::egress::client_for(server_url, std::time::Duration::from_secs(15)).await
        .map_err(|reason| CoreError::ValidationError { field: "server_url".to_string(), reason })?;

    let mut req = client.post(server_url).json(&json!({
        "jsonrpc": "2.0",
        "method": "tools/list",
        "params": Value::Null,
        "id": 1,
    }));
    if let Some(token) = super::secret::open(access_token).await? {
        req = req.bearer_auth(token);
    }

    let resp = req.send().await
        .map_err(|e| CoreError::Internal(format!("MCP discovery request to {} failed: {}", server_url, e)))?;

    if !resp.status().is_success() {
        return Err(CoreError::Internal(format!("MCP server {} returned HTTP {}", server_url, resp.status())));
    }

    let body: McpRpcResponse = resp.json().await
        .map_err(|e| CoreError::Internal(format!("MCP server {} returned an unparseable response: {}", server_url, e)))?;

    if let Some(err) = body.error {
        return Err(CoreError::Internal(format!("MCP server {} returned an error: {}", server_url, err)));
    }

    let tools = body.result
        .and_then(|r| r.get("tools").cloned())
        .and_then(|t| t.as_array().cloned())
        .unwrap_or_default();

    Ok(tools)
}

#[derive(Debug, Serialize)]
pub struct DiscoveryOutcome {
    pub connection_id:   Uuid,
    pub tool_count:       usize,
    pub schema_changed:   bool,
    pub new_schema_version: i32,
}

/// Discover a connection's current tools, compare against what's stored,
/// and persist: always updates `last_discovered_at`; only bumps
/// `schema_version` and writes a history row if the tool set actually
/// changed (added/removed/modified a tool) — repeated discovery of an
/// unchanged server is a cheap no-op on the version, not schema churn on
/// every poll.
pub async fn discover_and_store(connection_id: Uuid, pg: &PgPool) -> Result<DiscoveryOutcome, CoreError> {
    let conn_row = sqlx::query(
        r#"SELECT server_url, access_token, discovered_tools, schema_version
           FROM mcp_connections WHERE connection_id = $1 AND is_active = TRUE"#,
    )
    .bind(connection_id)
    .fetch_optional(pg)
    .await
    .map_err(|e: sqlx::Error| CoreError::Internal(e.to_string()))?
    .ok_or_else(|| CoreError::ValidationError {
        field: "connection_id".to_string(),
        reason: format!("no active MCP connection {}", connection_id),
    })?;

    use sqlx::Row;
    let server_url = conn_row.get::<String, _>("server_url");
    let access_token = conn_row.get::<Option<String>, _>("access_token");
    let discovered_tools = conn_row.get::<serde_json::Value, _>("discovered_tools");
    let schema_version = conn_row.get::<i32, _>("schema_version");

    let new_tools = fetch_remote_tools(&server_url, access_token.as_deref()).await?;
    let new_tools_value = serde_json::Value::Array(new_tools.clone());

    let schema_changed = new_tools_value != discovered_tools;
    let new_version = if schema_changed { schema_version + 1 } else { schema_version };

    sqlx::query(
        r#"UPDATE mcp_connections
           SET discovered_tools = $1, schema_version = $2, last_discovered_at = NOW(), updated_at = NOW()
           WHERE connection_id = $3"#,
    )
    .bind(&new_tools_value)
    .bind(new_version)
    .bind(connection_id)
    .execute(pg)
    .await
    .map_err(|e: sqlx::Error| CoreError::Internal(e.to_string()))?;

    if schema_changed {
        sqlx::query(
            r#"INSERT INTO mcp_tool_schema_history (connection_id, schema_version, tools_snapshot)
               VALUES ($1, $2, $3)"#,
        )
        .bind(connection_id)
        .bind(new_version)
        .bind(&new_tools_value)
        .execute(pg)
        .await
        .map_err(|e: sqlx::Error| CoreError::Internal(e.to_string()))?;
    }

    Ok(DiscoveryOutcome {
        connection_id,
        tool_count: new_tools.len(),
        schema_changed,
        new_schema_version: new_version,
    })
}
