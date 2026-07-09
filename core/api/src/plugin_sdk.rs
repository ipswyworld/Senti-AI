// core/api/src/plugin_sdk.rs
// Track 2 Wave 5: Plugin SDK — third-party agents/dashboards/connectors/
// workflows/industry packs, registered against the real MCP Layer (Wave
// 1.8) and Capability Registry (Wave 1.9) rather than a parallel system.
use axum::extract::{State, Path};
use axum::Json;
use serde::Deserialize;
use uuid::Uuid;
use crate::{AppState, error::AppError, auth::Claims};

#[derive(Debug, Deserialize)]
pub struct InstallPluginPayload {
    pub plugin_key:        String,
    pub display_name:      String,
    pub description:       Option<String>,
    pub plugin_type:       String, // agent|dashboard|connector|workflow|industry_pack
    pub version:           Option<String>,
    pub manifest:          Option<serde_json::Value>,
    pub mcp_connection_id: Option<Uuid>,
}

pub async fn install_plugin(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<InstallPluginPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone();
    let installed_by = claims.sub.clone();
    let plugin_id = Uuid::new_v4();
    let version = payload.version.unwrap_or_else(|| "1.0.0".to_string());
    let manifest = payload.manifest.unwrap_or_else(|| serde_json::json!({}));

    sqlx::query!(
        r#"INSERT INTO plugins (plugin_id, tenant_id, plugin_key, display_name, description, plugin_type, version, manifest, mcp_connection_id, installed_by)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)"#,
        plugin_id, tenant_id, payload.plugin_key, payload.display_name, payload.description,
        payload.plugin_type, version, manifest, payload.mcp_connection_id, installed_by,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({ "plugin_id": plugin_id, "status": "installed" })))
}

pub async fn list_plugins(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    let tenant_id = claims.tenant_id.clone();
    let rows = sqlx::query!(
        r#"SELECT plugin_id, plugin_key, display_name, plugin_type, version, is_active
           FROM plugins WHERE tenant_id IS NULL OR tenant_id = $1 ORDER BY created_at DESC"#,
        tenant_id,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| serde_json::json!({
        "plugin_id": r.plugin_id, "plugin_key": r.plugin_key, "display_name": r.display_name,
        "plugin_type": r.plugin_type, "version": r.version, "is_active": r.is_active,
    })).collect()))
}

pub async fn uninstall_plugin(
    State(state): State<AppState>,
    _claims: Claims,
    Path(plugin_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    sqlx::query!("UPDATE plugins SET is_active = FALSE WHERE plugin_id = $1", plugin_id)
        .execute(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    Ok(Json(serde_json::json!({ "plugin_id": plugin_id, "status": "uninstalled" })))
}
