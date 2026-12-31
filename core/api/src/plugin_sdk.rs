// core/api/src/plugin_sdk.rs
// Track 2 Wave 5: Plugin SDK — third-party agents/dashboards/connectors/
// workflows/industry packs, registered against the real MCP Layer (Wave
// 1.8) and Capability Registry (Wave 1.9) rather than a parallel system.
//
// Now wired to core::pack_common (Open Items: packs/pack_common/) - the
// original version of this file accepted any manifest/plugin_type with
// zero validation and had no lifecycle event trail (confirmed directly
// before this change, not assumed). install_plugin now rejects an
// invalid manifest instead of silently persisting it; every lifecycle
// transition (install/activate/deactivate/uninstall) writes a real
// pack_events row. activate_plugin/deactivate_plugin are new - only
// uninstall (which just flipped is_active permanently) existed before.
use axum::extract::{State, Path};
use axum::Json;
use serde::Deserialize;
use uuid::Uuid;
use senti_core::pack_common::{validate_manifest, PackValidationError, PackEventKind, events};
use crate::{AppState, error::{require_found, AppError}, auth::Claims};

#[derive(Debug, Deserialize)]
pub struct InstallPluginPayload {
    pub plugin_key:        String,
    pub display_name:      String,
    pub description:       Option<String>,
    pub plugin_type:       String, // see core::pack_common::PackCategory::from_str_loose for the full valid set
    pub version:           Option<String>,
    pub manifest:          Option<serde_json::Value>,
    pub mcp_connection_id: Option<Uuid>,
}

impl From<PackValidationError> for AppError {
    fn from(e: PackValidationError) -> Self {
        // Pre-existing bug found while extending this file:
        // AppError::ValidationError { field, reason } doesn't exist —
        // core/api/src/error.rs only has AppError::Validation(String).
        // Fixed here rather than left in place, since it would have
        // failed to compile the moment this `impl From` was ever
        // exercised via `?` (install_plugin's validate_manifest call).
        AppError::Validation(format!("manifest: {}", e))
    }
}

pub async fn install_plugin(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<InstallPluginPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone();
    // Without a workspace the row would be platform-wide, visible to every customer.
    if tenant_id.is_none() && claims.tier != "staff" {
        return Err(AppError::Forbidden("Plugins are installed into a workspace.".to_string()));
    }
    let installed_by = claims.sub.clone();
    let plugin_id = Uuid::new_v4();
    let version = payload.version.clone().unwrap_or_else(|| "1.0.0".to_string());
    let manifest = payload.manifest.clone().unwrap_or_else(|| serde_json::json!({}));

    // Validate against the real pack_common contract before persisting
    // anything - fills in pack_key/display_name/category/version from
    // the top-level request fields if the nested manifest omitted them,
    // so a caller isn't forced to duplicate the same values in two
    // places, then validates the merged result for real.
    let merged = {
        let mut m = manifest.clone();
        if let Some(obj) = m.as_object_mut() {
            obj.entry("pack_key").or_insert_with(|| serde_json::json!(payload.plugin_key));
            obj.entry("display_name").or_insert_with(|| serde_json::json!(payload.display_name));
            obj.entry("category").or_insert_with(|| serde_json::json!(payload.plugin_type));
            obj.entry("version").or_insert_with(|| serde_json::json!(version));
        }
        m
    };
    validate_manifest(&merged)?;

    sqlx::query!(
        r#"INSERT INTO plugins (plugin_id, tenant_id, plugin_key, display_name, description, plugin_type, version, manifest, mcp_connection_id, installed_by)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)"#,
        plugin_id, tenant_id, payload.plugin_key, payload.display_name, payload.description,
        payload.plugin_type, version, manifest, payload.mcp_connection_id, installed_by,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    // Best-effort event log - a failed write here shouldn't roll back a
    // successful install (see pack_common::events' own doc comment).
    if let Err(e) = events::record_event(&state.pg, plugin_id, PackEventKind::Installed, None, Some(installed_by.as_str())).await {
        tracing::warn!("failed to record pack_events row for install of {}: {}", plugin_id, e);
    }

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

/// Turns a plugin on or off for whoever owns it: a workspace its own plugins, Senti's staff the platform-wide ones
/// (they are shared rows, so one workspace switching one off used to switch it off for everyone).
async fn set_active(state: &AppState, claims: &Claims, plugin_id: Uuid, active: bool) -> Result<(), AppError> {
    let done = sqlx::query(
        "UPDATE plugins SET is_active = $2 WHERE plugin_id = $1 AND (tenant_id = $3 OR (tenant_id IS NULL AND $4))",
    )
    .bind(plugin_id)
    .bind(active)
    .bind(claims.tenant_id.as_deref())
    .bind(claims.tier == "staff")
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    require_found(done.rows_affected(), "plugin")
}

/// New - activate/deactivate didn't exist before as distinct actions,
/// only uninstall (a one-way flip of is_active with no way back short of
/// reinstalling). A pack a tenant wants to temporarily disable without
/// losing its configuration/manifest needs this distinction.
pub async fn activate_plugin(
    State(state): State<AppState>,
    claims: Claims,
    Path(plugin_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    set_active(&state, &claims, plugin_id, true).await?;
    if let Err(e) = events::record_event(&state.pg, plugin_id, PackEventKind::Activated, None, Some(claims.sub.as_str())).await {
        tracing::warn!("failed to record pack_events row for activate of {}: {}", plugin_id, e);
    }
    Ok(Json(serde_json::json!({ "plugin_id": plugin_id, "status": "active" })))
}

pub async fn deactivate_plugin(
    State(state): State<AppState>,
    claims: Claims,
    Path(plugin_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    set_active(&state, &claims, plugin_id, false).await?;
    if let Err(e) = events::record_event(&state.pg, plugin_id, PackEventKind::Deactivated, None, Some(claims.sub.as_str())).await {
        tracing::warn!("failed to record pack_events row for deactivate of {}: {}", plugin_id, e);
    }
    Ok(Json(serde_json::json!({ "plugin_id": plugin_id, "status": "inactive" })))
}

pub async fn uninstall_plugin(
    State(state): State<AppState>,
    claims: Claims,
    Path(plugin_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    set_active(&state, &claims, plugin_id, false).await?;
    if let Err(e) = events::record_event(&state.pg, plugin_id, PackEventKind::Uninstalled, None, Some(claims.sub.as_str())).await {
        tracing::warn!("failed to record pack_events row for uninstall of {}: {}", plugin_id, e);
    }
    Ok(Json(serde_json::json!({ "plugin_id": plugin_id, "status": "uninstalled" })))
}

/// New - exposes the real event history pack_common::events now writes;
/// nothing surfaced this before since the events themselves didn't exist.
pub async fn plugin_history(
    State(state): State<AppState>,
    claims: Claims,
    Path(plugin_id): Path<Uuid>,
) -> Result<Json<Vec<events::PackEventRow>>, AppError> {
    // A-60: same visibility rule as get_plugin (a public plugin, or one of the caller's workspace).
    let visible: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM plugins WHERE plugin_id = $1 AND (tenant_id IS NULL OR tenant_id = $2))",
    )
    .bind(plugin_id).bind(claims.tenant_id.as_deref())
    .fetch_one(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    if !visible {
        return Err(AppError::NotFound(format!("plugin {plugin_id} not found")));
    }
    let rows = events::history(&state.pg, plugin_id).await
        .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    Ok(Json(rows))
}

pub async fn get_plugin(
    State(state): State<AppState>,
    claims: Claims,
    Path(plugin_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone();
    let row = sqlx::query!(
        r#"SELECT plugin_id, plugin_key, display_name, description, plugin_type, version, manifest, is_active, published, created_at, updated_at
           FROM plugins WHERE plugin_id = $1 AND (tenant_id IS NULL OR tenant_id = $2)"#,
        plugin_id, tenant_id,
    ).fetch_optional(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?
        .ok_or_else(|| AppError::NotFound(format!("plugin {} not found", plugin_id)))?;

    Ok(Json(serde_json::json!({
        "plugin_id": row.plugin_id, "plugin_key": row.plugin_key, "display_name": row.display_name,
        "description": row.description, "plugin_type": row.plugin_type, "version": row.version,
        "manifest": row.manifest, "is_active": row.is_active, "published": row.published,
        "created_at": row.created_at, "updated_at": row.updated_at,
    })))
}

#[derive(Debug, Deserialize)]
pub struct UpdatePluginConfigPayload {
    pub display_name: Option<String>,
    pub description:  Option<String>,
    pub manifest:     Option<serde_json::Value>,
}

/// Real config-update path — re-validates a changed manifest against
/// the same pack_common contract install_plugin enforces, so an update
/// can't silently corrupt a previously-valid manifest into an invalid
/// one.
pub async fn update_plugin_config(
    State(state): State<AppState>,
    claims: Claims,
    Path(plugin_id): Path<Uuid>,
    Json(payload): Json<UpdatePluginConfigPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone();

    if let Some(manifest) = &payload.manifest {
        validate_manifest(manifest)?;
    }

    let done = sqlx::query!(
        r#"UPDATE plugins SET
             display_name = COALESCE($1, display_name),
             description = COALESCE($2, description),
             manifest = COALESCE($3, manifest),
             updated_at = NOW()
           WHERE plugin_id = $4 AND (tenant_id = $5 OR (tenant_id IS NULL AND $6))"#,
        payload.display_name, payload.description, payload.manifest, plugin_id, tenant_id, claims.tier == "staff",
    ).execute(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    require_found(done.rows_affected(), "plugin")?;

    if let Err(e) = events::record_event(&state.pg, plugin_id, PackEventKind::ConfigUpdated, None, Some(claims.sub.as_str())).await {
        tracing::warn!("failed to record pack_events row for config update of {}: {}", plugin_id, e);
    }

    Ok(Json(serde_json::json!({ "plugin_id": plugin_id, "status": "updated" })))
}

/// Real platform-wide marketplace catalog — distinct from list_plugins
/// (which returns a tenant's own installed set, mixed with
/// platform-wide ones). Only published, platform-wide (tenant_id IS
/// NULL) rows are browsable here — the real gate a `published` flag
/// exists to enforce (see migrations/20250101000052).
pub async fn list_marketplace_plugins(
    State(state): State<AppState>,
    _claims: Claims,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    let rows = sqlx::query!(
        r#"SELECT plugin_id, plugin_key, display_name, description, plugin_type, version
           FROM plugins WHERE tenant_id IS NULL AND published = TRUE AND is_active
           ORDER BY display_name ASC"#,
    ).fetch_all(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| serde_json::json!({
        "plugin_id": r.plugin_id, "plugin_key": r.plugin_key, "display_name": r.display_name,
        "description": r.description, "plugin_type": r.plugin_type, "version": r.version,
    })).collect()))
}

/// Real publish gate — a platform-wide plugin must be explicitly
/// published before list_marketplace_plugins surfaces it, so a
/// still-being-staged platform plugin can't leak into every tenant's
/// marketplace browse the moment it's created.
pub async fn publish_plugin(
    State(state): State<AppState>,
    claims: Claims,
    Path(plugin_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    if claims.tier != "staff" {
        return Err(AppError::Forbidden("Only Senti staff can publish to the marketplace.".to_string()));
    }
    let is_platform_wide = sqlx::query_scalar!(
        "SELECT EXISTS(SELECT 1 FROM plugins WHERE plugin_id = $1 AND tenant_id IS NULL)",
        plugin_id,
    ).fetch_one(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    if !is_platform_wide.unwrap_or(false) {
        return Err(AppError::Validation("only platform-wide plugins (tenant_id IS NULL) can be published to the marketplace".to_string()));
    }

    sqlx::query!("UPDATE plugins SET published = TRUE, updated_at = NOW() WHERE plugin_id = $1", plugin_id)
        .execute(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    if let Err(e) = events::record_event(&state.pg, plugin_id, PackEventKind::Published, None, Some(claims.sub.as_str())).await {
        tracing::warn!("failed to record pack_events row for publish of {}: {}", plugin_id, e);
    }

    Ok(Json(serde_json::json!({ "plugin_id": plugin_id, "status": "published" })))
}
