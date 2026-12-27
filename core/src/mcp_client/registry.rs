// core/src/mcp_client/registry.rs
//
// Track 2 Wave 1.8: MCP connection registry — real CRUD over
// `mcp_connections`, which previously only had a reader
// (`loader::load_mcp_tools`) and no way to actually register, list, or
// deregister a connection anywhere in the codebase (confirmed via search
// before writing this — the table existed, nothing wrote to it).

use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;
use crate::error::CoreError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpConnectionSummary {
    pub connection_id:      Uuid,
    pub item_slug:          String,
    pub server_name:        String,
    pub server_url:         String,
    pub auth_type:          String,
    pub is_active:          bool,
    pub schema_version:     i32,
    pub last_discovered_at: Option<chrono::DateTime<chrono::Utc>>,
    pub connected_at:       chrono::DateTime<chrono::Utc>,
}

pub struct RegisterConnectionRequest<'a> {
    pub item_slug:   &'a str,
    pub user_hash:   Option<&'a str>,
    pub tenant_id:   Option<&'a str>,
    pub server_name: &'a str,
    pub server_url:  &'a str,
    pub auth_type:   &'a str,
    /// The plain tokens; `register_connection` seals them before they reach the table.
    pub access_token:  Option<&'a str>,
    pub refresh_token: Option<&'a str>,
}

/// Register a new MCP server connection. Does not discover its tools —
/// call `discovery::discover_and_store` right after (or on a schedule)
/// to actually populate `discovered_tools`; registering and discovering
/// are deliberately separate steps so a connection can be re-registered
/// (credential rotation) without forcing an immediate live call to the
/// remote server.
pub async fn register_connection(
    req: RegisterConnectionRequest<'_>,
    pg:  &PgPool,
) -> Result<Uuid, CoreError> {
    if req.user_hash.is_none() && req.tenant_id.is_none() {
        return Err(CoreError::ValidationError {
            field: "user_hash/tenant_id".to_string(),
            reason: "a connection must be scoped to at least a user or a tenant".to_string(),
        });
    }

    // Refuse an address we would never call before storing it.
    super::egress::client_for(req.server_url, std::time::Duration::from_secs(5)).await
        .map_err(|reason| CoreError::ValidationError { field: "server_url".to_string(), reason })?;
    let scope = super::secret::scope(req.tenant_id, req.user_hash);
    let access_token = super::secret::seal_opt(&scope, req.access_token).await?;
    let refresh_token = super::secret::seal_opt(&scope, req.refresh_token).await?;

    let connection_id = Uuid::new_v4();
    sqlx::query(
        r#"INSERT INTO mcp_connections
               (connection_id, item_slug, user_hash, tenant_id, server_name, server_url,
                auth_type, access_token, refresh_token)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)"#,
    )
    .bind(connection_id)
    .bind(req.item_slug)
    .bind(req.user_hash)
    .bind(req.tenant_id)
    .bind(req.server_name)
    .bind(req.server_url)
    .bind(req.auth_type)
    .bind(access_token)
    .bind(refresh_token)
    .execute(pg)
    .await
    .map_err(|e: sqlx::Error| CoreError::Internal(e.to_string()))?;

    Ok(connection_id)
}

pub async fn deregister_connection(connection_id: Uuid, pg: &PgPool) -> Result<(), CoreError> {
    sqlx::query(
        "UPDATE mcp_connections SET is_active = FALSE, updated_at = NOW() WHERE connection_id = $1",
    )
    .bind(connection_id)
    .execute(pg)
    .await
    .map_err(|e: sqlx::Error| CoreError::Internal(e.to_string()))?;
    Ok(())
}

pub async fn list_connections(
    user_hash: Option<&str>,
    tenant_id: Option<&str>,
    pg: &PgPool,
) -> Result<Vec<McpConnectionSummary>, CoreError> {
    let rows = sqlx::query(
        r#"SELECT connection_id, item_slug, server_name, server_url, auth_type,
                  is_active, schema_version, last_discovered_at, connected_at
           FROM mcp_connections
           WHERE (user_hash = $1 OR tenant_id = $2) AND is_active = TRUE
           ORDER BY connected_at DESC"#,
    )
    .bind(user_hash)
    .bind(tenant_id)
    .fetch_all(pg)
    .await
    .map_err(|e: sqlx::Error| CoreError::Internal(e.to_string()))?;

    use sqlx::Row;
    Ok(rows.into_iter().map(|r| McpConnectionSummary {
        connection_id: r.get::<Uuid, _>("connection_id"),
        item_slug: r.get::<String, _>("item_slug"),
        server_name: r.get::<String, _>("server_name"),
        server_url: r.get::<String, _>("server_url"),
        auth_type: r.get::<String, _>("auth_type"),
        is_active: r.get::<bool, _>("is_active"),
        schema_version: r.get::<i32, _>("schema_version"),
        last_discovered_at: r.get::<Option<chrono::DateTime<chrono::Utc>>, _>("last_discovered_at"),
        connected_at: r.get::<chrono::DateTime<chrono::Utc>, _>("connected_at"),
    }).collect())
}
