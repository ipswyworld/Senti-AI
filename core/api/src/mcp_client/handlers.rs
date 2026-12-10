// core/api/src/mcp_client/handlers.rs
//
// Track 2 Wave 1.8: HTTP surface over the new MCP registry/discovery/
// permissions modules in senti_core::mcp_client.

use axum::extract::{State, Path};
use axum::Json;
use serde::Deserialize;
use uuid::Uuid;
use senti_core::mcp_client::{registry, discovery, permissions};
use senti_core::mcp_client::registry::RegisterConnectionRequest;
use crate::{AppState, error::AppError, auth::Claims};

#[derive(Debug, Deserialize)]
pub struct RegisterConnectionPayload {
    pub item_slug:     String,
    pub server_name:   String,
    pub server_url:    String,
    pub auth_type:     String,
    pub access_token:  Option<String>,
    pub refresh_token: Option<String>,
}

pub async fn register_connection(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<RegisterConnectionPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone();
    let user_hash = claims.sub.clone();

    let connection_id = registry::register_connection(
        RegisterConnectionRequest {
            item_slug: &payload.item_slug,
            user_hash: Some(&user_hash),
            tenant_id: tenant_id.as_deref(),
            server_name: &payload.server_name,
            server_url: &payload.server_url,
            auth_type: &payload.auth_type,
            access_token: payload.access_token.as_deref(),
            refresh_token: payload.refresh_token.as_deref(),
        },
        &state.pg,
    )
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({ "connection_id": connection_id, "status": "registered" })))
}

pub async fn list_connections(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<Json<Vec<registry::McpConnectionSummary>>, AppError> {
    let connections = registry::list_connections(
        Some(&claims.sub),
        claims.tenant_id.as_deref(),
        &state.pg,
    )
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(connections))
}

/// 404 unless the connection is the caller's own or their workspace's (A-60: these two handlers ignored the caller).
async fn require_own_connection(state: &AppState, claims: &Claims, connection_id: Uuid) -> Result<(), AppError> {
    let owned: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM mcp_connections WHERE connection_id = $1 \
         AND (user_hash = $2 OR (tenant_id IS NOT NULL AND tenant_id = $3)))",
    )
    .bind(connection_id).bind(&claims.sub).bind(claims.tenant_id.as_deref())
    .fetch_one(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    if owned { Ok(()) } else { Err(AppError::NotFound(format!("connection {connection_id} not found"))) }
}

pub async fn deregister_connection(
    State(state): State<AppState>,
    claims: Claims,
    Path(connection_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    require_own_connection(&state, &claims, connection_id).await?;
    registry::deregister_connection(connection_id, &state.pg)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(Json(serde_json::json!({ "connection_id": connection_id, "status": "deregistered" })))
}

pub async fn trigger_discovery(
    State(state): State<AppState>,
    claims: Claims,
    Path(connection_id): Path<Uuid>,
) -> Result<Json<discovery::DiscoveryOutcome>, AppError> {
    require_own_connection(&state, &claims, connection_id).await?;
    let outcome = discovery::discover_and_store(connection_id, &state.pg)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(Json(outcome))
}

#[derive(Debug, Deserialize)]
pub struct SetToolPermissionPayload {
    pub tool_name:  String,
    pub is_enabled: bool,
}

pub async fn set_tool_permission(
    State(state): State<AppState>,
    claims: Claims,
    Path(connection_id): Path<Uuid>,
    Json(payload): Json<SetToolPermissionPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    permissions::set_tool_enabled(connection_id, &payload.tool_name, payload.is_enabled, &claims.sub, &state.pg)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(Json(serde_json::json!({ "connection_id": connection_id, "tool_name": payload.tool_name, "is_enabled": payload.is_enabled })))
}
