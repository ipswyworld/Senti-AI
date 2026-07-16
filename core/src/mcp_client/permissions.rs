// core/src/mcp_client/permissions.rs
//
// Track 2 Wave 1.8: per-tool enable/disable within an MCP connection.
// Previously all-or-nothing: a connection's `is_active` flag was the only
// lever, meaning disabling one problematic/unwanted tool on an otherwise-
// fine connection meant disabling every tool that connection exposed.

use sqlx::PgPool;
use uuid::Uuid;
use crate::error::CoreError;

/// A tool is enabled by default the moment it's discovered — an explicit
/// row in `mcp_tool_permissions` is only needed to *disable* one, so a
/// missing row means "enabled" (matches the same "absence = default
/// allowed" pattern `platform_roles`/`workspace_templates` already use
/// elsewhere in this schema, rather than requiring a permission row for
/// every single discovered tool up front).
pub async fn is_tool_enabled(connection_id: Uuid, tool_name: &str, pg: &PgPool) -> Result<bool, CoreError> {
    let row = sqlx::query(
        "SELECT is_enabled FROM mcp_tool_permissions WHERE connection_id = $1 AND tool_name = $2",
    )
    .bind(connection_id)
    .bind(tool_name)
    .fetch_optional(pg)
    .await
    .map_err(|e: sqlx::Error| CoreError::Internal(e.to_string()))?;

    if let Some(r) = row {
        use sqlx::Row;
        Ok(r.get::<bool, _>("is_enabled"))
    } else {
        Ok(true)
    }
}

pub async fn set_tool_enabled(
    connection_id: Uuid,
    tool_name: &str,
    is_enabled: bool,
    actor: &str,
    pg: &PgPool,
) -> Result<(), CoreError> {
    sqlx::query(
        r#"INSERT INTO mcp_tool_permissions (connection_id, tool_name, is_enabled, disabled_by, disabled_at)
           VALUES ($1, $2, $3, $4, CASE WHEN $3 THEN NULL ELSE NOW() END)
           ON CONFLICT (connection_id, tool_name) DO UPDATE SET
               is_enabled  = EXCLUDED.is_enabled,
               disabled_by = CASE WHEN EXCLUDED.is_enabled THEN NULL ELSE $4 END,
               disabled_at = CASE WHEN EXCLUDED.is_enabled THEN NULL ELSE NOW() END"#,
    )
    .bind(connection_id)
    .bind(tool_name)
    .bind(is_enabled)
    .bind(actor)
    .execute(pg)
    .await
    .map_err(|e: sqlx::Error| CoreError::Internal(e.to_string()))?;
    Ok(())
}

/// Every tool explicitly disabled for a connection — used by
/// `loader::load_mcp_tools` to filter the discovered set down to what's
/// actually permitted before handing tools to the pipeline.
pub async fn disabled_tools(connection_id: Uuid, pg: &PgPool) -> Result<Vec<String>, CoreError> {
    let rows = sqlx::query(
        "SELECT tool_name FROM mcp_tool_permissions WHERE connection_id = $1 AND is_enabled = FALSE",
    )
    .bind(connection_id)
    .fetch_all(pg)
    .await
    .map_err(|e: sqlx::Error| CoreError::Internal(e.to_string()))?;

    use sqlx::Row;
    Ok(rows.into_iter().map(|r| r.get::<String, _>("tool_name")).collect())
}
