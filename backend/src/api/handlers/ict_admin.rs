// backend/src/api/handlers/ict_admin.rs

use axum::{
    extract::{State, Path},
    Json,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use sqlx::Row;
use crate::{AppState, error::AppError};
use crate::auth::extractor::AuthUser;

#[derive(Debug, Deserialize, Serialize)]
pub struct PortalConfigInput {
    pub config_name:           String,
    pub role_label:            String,
    pub description:           Option<String>,
    pub default_mode:          String,
    pub left_panel_config:     serde_json::Value,
    pub right_panel_config:    serde_json::Value,
    pub chat_config:           serde_json::Value,
    pub allowed_tool_slugs:    Vec<String>,
    pub allowed_data_sources:  Vec<String>,
    pub pinned_workflow_slugs: Vec<String>,
    pub widget_layout:         Vec<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
pub struct AssignPortalInput {
    pub config_id: Uuid,
    pub notes:     Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct InviteUserInput {
    pub email: String,
    pub name:  String,
    pub role:  String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct BrandingInput {
    pub display_name:         String,
    pub short_name:           Option<String>,
    pub logo_url:             Option<String>,
    pub logo_dark_url:        Option<String>,
    pub favicon_url:          Option<String>,
    pub primary_color:        String,
    pub secondary_color:      Option<String>,
    pub accent_color:         Option<String>,
    pub font_heading:         String,
    pub font_body:            String,
    pub subdomain:            Option<String>,
    pub custom_domain:        Option<String>,
    pub login_background_url: Option<String>,
    pub welcome_message:      Option<String>,
    pub footer_text:          Option<String>,
    pub support_email:        Option<String>,
    pub support_phone:        Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct RoleInput {
    pub role_key:         String,
    pub role_label:       String,
    pub role_category:    String,
    pub permission_level: i32,
    pub description:      Option<String>,
}

pub async fn list_portal_configs(
    State(state): State<AppState>,
    auth:         AuthUser,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    let tenant_id = auth.tenant_id.as_deref().ok_or_else(|| AppError::Auth("No tenant context".to_string()))?;

    let rows = sqlx::query(
        "SELECT config_id, config_name, role_label, description, default_mode, \
                left_panel_config, right_panel_config, chat_config, \
                allowed_tool_slugs, allowed_data_sources, pinned_workflow_slugs, \
                widget_layout, is_active FROM portal_configs \
         WHERE tenant_id = $1 AND is_active = TRUE ORDER BY config_name ASC"
    )
    .bind(tenant_id)
    .fetch_all(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let configs = rows.into_iter().map(|row| {
        serde_json::json!({
            "config_id":             row.get::<Uuid, _>("config_id"),
            "config_name":           row.get::<String, _>("config_name"),
            "role_label":            row.get::<String, _>("role_label"),
            "description":           row.get::<Option<String>, _>("description"),
            "default_mode":          row.get::<String, _>("default_mode"),
            "left_panel_config":     row.get::<serde_json::Value, _>("left_panel_config"),
            "right_panel_config":    row.get::<serde_json::Value, _>("right_panel_config"),
            "chat_config":           row.get::<serde_json::Value, _>("chat_config"),
            "allowed_tool_slugs":    row.get::<Vec<String>, _>("allowed_tool_slugs"),
            "allowed_data_sources":  row.get::<Vec<String>, _>("allowed_data_sources"),
            "pinned_workflow_slugs": row.get::<Vec<String>, _>("pinned_workflow_slugs"),
            "widget_layout":         row.get::<serde_json::Value, _>("widget_layout"),
            "is_active":             row.get::<bool, _>("is_active"),
        })
    }).collect();

    Ok(Json(configs))
}

pub async fn create_portal_config(
    State(state): State<AppState>,
    auth:         AuthUser,
    Json(input):  Json<PortalConfigInput>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = auth.tenant_id.as_deref().ok_or_else(|| AppError::Auth("No tenant context".to_string()))?;
    let config_id = Uuid::new_v4();

    sqlx::query(
        "INSERT INTO portal_configs (config_id, tenant_id, config_name, role_label, description, \
                                    default_mode, left_panel_config, right_panel_config, chat_config, \
                                    allowed_tool_slugs, allowed_data_sources, pinned_workflow_slugs, \
                                    widget_layout, is_active, created_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, TRUE, $14)"
    )
    .bind(&config_id)
    .bind(tenant_id)
    .bind(&input.config_name)
    .bind(&input.role_label)
    .bind(&input.description)
    .bind(&input.default_mode)
    .bind(&input.left_panel_config)
    .bind(&input.right_panel_config)
    .bind(&input.chat_config)
    .bind(&input.allowed_tool_slugs)
    .bind(&input.allowed_data_sources)
    .bind(&input.pinned_workflow_slugs)
    .bind(serde_json::Value::Array(input.widget_layout.clone()))
    .bind(&auth.user_hash)
    .execute(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    // Audit log
    let after_state = serde_json::to_value(&input).unwrap_or(serde_json::Value::Null);
    let _ = sqlx::query(
        "INSERT INTO ict_admin_audit (tenant_id, admin_user_hash, action, entity_type, entity_id, after_state) \
         VALUES ($1, $2, 'create_portal', 'portal_config', $3, $4)"
    )
    .bind(tenant_id)
    .bind(&auth.user_hash)
    .bind(config_id.to_string())
    .bind(&after_state)
    .execute(&state.pg)
    .await;

    Ok(Json(serde_json::json!({
        "config_id": config_id,
        "status": "created"
    })))
}

pub async fn update_portal_config(
    State(state): State<AppState>,
    auth:         AuthUser,
    Path(id):     Path<Uuid>,
    Json(input):  Json<PortalConfigInput>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = auth.tenant_id.as_deref().ok_or_else(|| AppError::Auth("No tenant context".to_string()))?;

    // Load before state for audit
    let before_row = sqlx::query(
        "SELECT config_name, role_label, description, default_mode, left_panel_config, \
                right_panel_config, chat_config, allowed_tool_slugs, allowed_data_sources, \
                pinned_workflow_slugs, widget_layout FROM portal_configs \
         WHERE config_id = $1 AND tenant_id = $2"
    )
    .bind(&id)
    .bind(tenant_id)
    .fetch_optional(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let before_state = before_row.map(|row| {
        serde_json::json!({
            "config_name":           row.get::<String, _>("config_name"),
            "role_label":            row.get::<String, _>("role_label"),
            "description":           row.get::<Option<String>, _>("description"),
            "default_mode":          row.get::<String, _>("default_mode"),
            "left_panel_config":     row.get::<serde_json::Value, _>("left_panel_config"),
            "right_panel_config":    row.get::<serde_json::Value, _>("right_panel_config"),
            "chat_config":           row.get::<serde_json::Value, _>("chat_config"),
            "allowed_tool_slugs":    row.get::<Vec<String>, _>("allowed_tool_slugs"),
            "allowed_data_sources":  row.get::<Vec<String>, _>("allowed_data_sources"),
            "pinned_workflow_slugs": row.get::<Vec<String>, _>("pinned_workflow_slugs"),
            "widget_layout":         row.get::<serde_json::Value, _>("widget_layout"),
        })
    });

    sqlx::query(
        "UPDATE portal_configs SET config_name = $1, role_label = $2, description = $3, default_mode = $4, \
                                   left_panel_config = $5, right_panel_config = $6, chat_config = $7, \
                                   allowed_tool_slugs = $8, allowed_data_sources = $9, pinned_workflow_slugs = $10, \
                                   widget_layout = $11, updated_at = NOW() \
         WHERE config_id = $12 AND tenant_id = $13"
    )
    .bind(&input.config_name)
    .bind(&input.role_label)
    .bind(&input.description)
    .bind(&input.default_mode)
    .bind(&input.left_panel_config)
    .bind(&input.right_panel_config)
    .bind(&input.chat_config)
    .bind(&input.allowed_tool_slugs)
    .bind(&input.allowed_data_sources)
    .bind(&input.pinned_workflow_slugs)
    .bind(serde_json::Value::Array(input.widget_layout.clone()))
    .bind(&id)
    .bind(tenant_id)
    .execute(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    // Invalidate Redis cache
    let cache_key_pattern = format!("portal:*:{}", tenant_id);
    if let Ok(mut conn) = state.redis.get().await {
        // Find matching keys and delete them
        if let Ok(keys) = deadpool_redis::redis::cmd("KEYS")
            .arg(&cache_key_pattern)
            .query_async::<_, Vec<String>>(&mut conn).await {
            for key in keys {
                let _: () = deadpool_redis::redis::cmd("DEL")
                    .arg(key)
                    .query_async(&mut conn).await.unwrap_or(());
            }
        }
    }

    // Audit log
    let after_state = serde_json::to_value(&input).unwrap_or(serde_json::Value::Null);
    let _ = sqlx::query(
        "INSERT INTO ict_admin_audit (tenant_id, admin_user_hash, action, entity_type, entity_id, before_state, after_state) \
         VALUES ($1, $2, 'update_portal', 'portal_config', $3, $4, $5)"
    )
    .bind(tenant_id)
    .bind(&auth.user_hash)
    .bind(id.to_string())
    .bind(&before_state)
    .bind(&after_state)
    .execute(&state.pg)
    .await;

    Ok(Json(serde_json::json!({
        "config_id": id,
        "status": "updated"
    })))
}

pub async fn delete_portal_config(
    State(state): State<AppState>,
    auth:         AuthUser,
    Path(id):     Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = auth.tenant_id.as_deref().ok_or_else(|| AppError::Auth("No tenant context".to_string()))?;

    sqlx::query(
        "UPDATE portal_configs SET is_active = FALSE, updated_at = NOW() \
         WHERE config_id = $1 AND tenant_id = $2"
    )
    .bind(&id)
    .bind(tenant_id)
    .execute(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    // Audit log
    let _ = sqlx::query(
        "INSERT INTO ict_admin_audit (tenant_id, admin_user_hash, action, entity_type, entity_id) \
         VALUES ($1, $2, 'delete_portal', 'portal_config', $3)"
    )
    .bind(tenant_id)
    .bind(&auth.user_hash)
    .bind(id.to_string())
    .execute(&state.pg)
    .await;

    Ok(Json(serde_json::json!({
        "config_id": id,
        "status": "deleted"
    })))
}

pub async fn list_tenant_users(
    State(state): State<AppState>,
    auth:         AuthUser,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    let tenant_id = auth.tenant_id.as_deref().ok_or_else(|| AppError::Auth("No tenant context".to_string()))?;

    let rows = sqlx::query(
        "SELECT tm.user_hash, tm.role, u.name_display, upa.config_id \
         FROM tenant_members tm \
         JOIN users u ON u.user_hash = tm.user_hash \
         LEFT JOIN user_portal_assignments upa ON upa.user_hash = tm.user_hash AND upa.tenant_id = tm.tenant_id \
         WHERE tm.tenant_id = $1"
    )
    .bind(tenant_id)
    .fetch_all(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let users = rows.into_iter().map(|row| {
        serde_json::json!({
            "user_hash":    row.get::<String, _>("user_hash"),
            "role":         row.get::<String, _>("role"),
            "name_display": row.get::<String, _>("name_display"),
            "config_id":    row.get::<Option<Uuid>, _>("config_id"),
        })
    }).collect();

    Ok(Json(users))
}

pub async fn assign_portal(
    State(state): State<AppState>,
    auth:         AuthUser,
    Path(hash):   Path<String>,
    Json(input):  Json<AssignPortalInput>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = auth.tenant_id.as_deref().ok_or_else(|| AppError::Auth("No tenant context".to_string()))?;

    sqlx::query(
        "INSERT INTO user_portal_assignments (user_hash, tenant_id, config_id, assigned_by, notes, is_active) \
         VALUES ($1, $2, $3, $4, $5, TRUE) \
         ON CONFLICT (user_hash, tenant_id) DO UPDATE \
         SET config_id = $3, assigned_by = $4, notes = $5, assigned_at = NOW(), is_active = TRUE"
    )
    .bind(&hash)
    .bind(tenant_id)
    .bind(&input.config_id)
    .bind(&auth.user_hash)
    .bind(&input.notes)
    .execute(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    // Invalidate user cache key
    let cache_key = format!("portal:{}:{}", hash, tenant_id);
    if let Ok(mut conn) = state.redis.get().await {
        let _: () = deadpool_redis::redis::cmd("DEL")
            .arg(&cache_key)
            .query_async(&mut conn).await.unwrap_or(());
    }

    // Audit log
    let _ = sqlx::query(
        "INSERT INTO ict_admin_audit (tenant_id, admin_user_hash, action, entity_type, entity_id) \
         VALUES ($1, $2, 'assign_portal', 'user_assignment', $3)"
    )
    .bind(tenant_id)
    .bind(&auth.user_hash)
    .bind(&hash)
    .execute(&state.pg)
    .await;

    Ok(Json(serde_json::json!({"ok": true})))
}

pub async fn invite_user(
    State(state): State<AppState>,
    auth:         AuthUser,
    Json(input):  Json<InviteUserInput>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = auth.tenant_id.as_deref().ok_or_else(|| AppError::Auth("No tenant context".to_string()))?;

    let user_hash = crate::security::hashing::hash_pii(&input.email, &state.config.jwt_secret);

    // Insert user row
    sqlx::query(
        "INSERT INTO users (user_hash, tier, name_display) \
         VALUES ($1, 'institutional', $2) \
         ON CONFLICT (user_hash) DO UPDATE SET name_display = $2"
    )
    .bind(&user_hash)
    .bind(&input.name)
    .execute(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    // Insert tenant member row
    sqlx::query(
        "INSERT INTO tenant_members (user_hash, tenant_id, role) \
         VALUES ($1, $2, $3) \
         ON CONFLICT (user_hash, tenant_id) DO UPDATE SET role = $3"
    )
    .bind(&user_hash)
    .bind(tenant_id)
    .bind(&input.role)
    .execute(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    // Audit log
    let _ = sqlx::query(
        "INSERT INTO ict_admin_audit (tenant_id, admin_user_hash, action, entity_type, entity_id) \
         VALUES ($1, $2, 'invite_user', 'user_assignment', $3)"
    )
    .bind(tenant_id)
    .bind(&auth.user_hash)
    .bind(&user_hash)
    .execute(&state.pg)
    .await;

    Ok(Json(serde_json::json!({
        "invited_user_hash": user_hash,
        "status": "invited"
    })))
}

pub async fn get_branding(
    State(state): State<AppState>,
    auth:         AuthUser,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = auth.tenant_id.as_deref().ok_or_else(|| AppError::Auth("No tenant context".to_string()))?;

    let row = sqlx::query(
        "SELECT display_name, short_name, logo_url, logo_dark_url, favicon_url, \
                primary_color, secondary_color, accent_color, font_heading, font_body, \
                subdomain, custom_domain, welcome_message, footer_text, support_email, support_phone \
         FROM tenant_branding WHERE tenant_id = $1"
    )
    .bind(tenant_id)
    .fetch_optional(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let branding = match row {
        Some(r) => {
            serde_json::json!({
                "display_name":         r.get::<String, _>("display_name"),
                "short_name":           r.get::<Option<String>, _>("short_name"),
                "logo_url":             r.get::<Option<String>, _>("logo_url"),
                "logo_dark_url":        r.get::<Option<String>, _>("logo_dark_url"),
                "favicon_url":          r.get::<Option<String>, _>("favicon_url"),
                "primary_color":        r.get::<String, _>("primary_color"),
                "secondary_color":      r.get::<Option<String>, _>("secondary_color"),
                "accent_color":         r.get::<Option<String>, _>("accent_color"),
                "font_heading":         r.get::<String, _>("font_heading"),
                "font_body":            r.get::<String, _>("font_body"),
                "subdomain":            r.get::<Option<String>, _>("subdomain"),
                "custom_domain":        r.get::<Option<String>, _>("custom_domain"),
                "welcome_message":      r.get::<Option<String>, _>("welcome_message"),
                "footer_text":          r.get::<Option<String>, _>("footer_text"),
                "support_email":        r.get::<Option<String>, _>("support_email"),
                "support_phone":        r.get::<Option<String>, _>("support_phone"),
            })
        }
        None => {
            // default branding
            serde_json::json!({
                "display_name":         "Senti AI",
                "short_name":           "Senti",
                "logo_url":             null,
                "logo_dark_url":        null,
                "favicon_url":          null,
                "primary_color":        "#00C896",
                "secondary_color":      null,
                "accent_color":         null,
                "font_heading":         "Syne",
                "font_body":            "Inter",
                "subdomain":            null,
                "custom_domain":        null,
                "welcome_message":      null,
                "footer_text":          null,
                "support_email":        null,
                "support_phone":        null,
            })
        }
    };

    Ok(Json(branding))
}

pub async fn update_branding(
    State(state): State<AppState>,
    auth:         AuthUser,
    Json(input):  Json<BrandingInput>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = auth.tenant_id.as_deref().ok_or_else(|| AppError::Auth("No tenant context".to_string()))?;

    // Load before state
    let before_row = sqlx::query(
        "SELECT display_name, short_name, logo_url, logo_dark_url, favicon_url, \
                primary_color, secondary_color, accent_color, font_heading, font_body, \
                subdomain, custom_domain, welcome_message, footer_text, support_email, support_phone \
         FROM tenant_branding WHERE tenant_id = $1"
    )
    .bind(tenant_id)
    .fetch_optional(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let before_state = before_row.map(|r| {
        serde_json::json!({
            "display_name":         r.get::<String, _>("display_name"),
            "short_name":           r.get::<Option<String>, _>("short_name"),
            "logo_url":             r.get::<Option<String>, _>("logo_url"),
            "logo_dark_url":        r.get::<Option<String>, _>("logo_dark_url"),
            "favicon_url":          r.get::<Option<String>, _>("favicon_url"),
            "primary_color":        r.get::<String, _>("primary_color"),
            "secondary_color":      r.get::<Option<String>, _>("secondary_color"),
            "accent_color":         r.get::<Option<String>, _>("accent_color"),
            "font_heading":         r.get::<String, _>("font_heading"),
            "font_body":            r.get::<String, _>("font_body"),
            "subdomain":            r.get::<Option<String>, _>("subdomain"),
            "custom_domain":        r.get::<Option<String>, _>("custom_domain"),
            "welcome_message":      r.get::<Option<String>, _>("welcome_message"),
            "footer_text":          r.get::<Option<String>, _>("footer_text"),
            "support_email":        r.get::<Option<String>, _>("support_email"),
            "support_phone":        r.get::<Option<String>, _>("support_phone"),
        })
    });

    sqlx::query(
        "INSERT INTO tenant_branding (tenant_id, display_name, short_name, logo_url, logo_dark_url, favicon_url, \
                                     primary_color, secondary_color, accent_color, font_heading, font_body, \
                                     subdomain, custom_domain, welcome_message, footer_text, support_email, support_phone, updated_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, NOW()) \
         ON CONFLICT (tenant_id) DO UPDATE \
         SET display_name = $2, short_name = $3, logo_url = $4, logo_dark_url = $5, favicon_url = $6, \
             primary_color = $7, secondary_color = $8, accent_color = $9, font_heading = $10, font_body = $11, \
             subdomain = $12, custom_domain = $13, welcome_message = $14, footer_text = $15, support_email = $16, support_phone = $17, updated_at = NOW()"
    )
    .bind(tenant_id)
    .bind(&input.display_name)
    .bind(&input.short_name)
    .bind(&input.logo_url)
    .bind(&input.logo_dark_url)
    .bind(&input.favicon_url)
    .bind(&input.primary_color)
    .bind(&input.secondary_color)
    .bind(&input.accent_color)
    .bind(&input.font_heading)
    .bind(&input.font_body)
    .bind(&input.subdomain)
    .bind(&input.custom_domain)
    .bind(&input.welcome_message)
    .bind(&input.footer_text)
    .bind(&input.support_email)
    .bind(&input.support_phone)
    .execute(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    // Invalidate Redis cache keys for all users under this tenant
    let cache_key_pattern = format!("portal:*:{}", tenant_id);
    if let Ok(mut conn) = state.redis.get().await {
        if let Ok(keys) = deadpool_redis::redis::cmd("KEYS")
            .arg(&cache_key_pattern)
            .query_async::<_, Vec<String>>(&mut conn).await {
            for key in keys {
                let _: () = deadpool_redis::redis::cmd("DEL")
                    .arg(key)
                    .query_async(&mut conn).await.unwrap_or(());
            }
        }
    }

    // Audit log
    let after_state = serde_json::to_value(&input).unwrap_or(serde_json::Value::Null);
    let _ = sqlx::query(
        "INSERT INTO ict_admin_audit (tenant_id, admin_user_hash, action, entity_type, before_state, after_state) \
         VALUES ($1, $2, 'update_branding', 'branding', $3, $4)"
    )
    .bind(tenant_id)
    .bind(&auth.user_hash)
    .bind(&before_state)
    .bind(&after_state)
    .execute(&state.pg)
    .await;

    Ok(Json(serde_json::json!({"ok": true})))
}

pub async fn list_roles(
    State(state): State<AppState>,
    auth:         AuthUser,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    let tenant_id = auth.tenant_id.as_deref().ok_or_else(|| AppError::Auth("No tenant context".to_string()))?;

    let rows = sqlx::query(
        "SELECT role_id, role_key, role_label, role_category, permission_level, description \
         FROM tenant_roles WHERE tenant_id = $1 AND is_active = TRUE ORDER BY role_label ASC"
    )
    .bind(tenant_id)
    .fetch_all(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let roles = rows.into_iter().map(|row| {
        serde_json::json!({
            "role_id":          row.get::<Uuid, _>("role_id"),
            "role_key":         row.get::<String, _>("role_key"),
            "role_label":       row.get::<String, _>("role_label"),
            "role_category":    row.get::<String, _>("role_category"),
            "permission_level": row.get::<i32, _>("permission_level"),
            "description":      row.get::<Option<String>, _>("description"),
        })
    }).collect();

    Ok(Json(roles))
}

pub async fn create_role(
    State(state): State<AppState>,
    auth:         AuthUser,
    Json(input):  Json<RoleInput>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = auth.tenant_id.as_deref().ok_or_else(|| AppError::Auth("No tenant context".to_string()))?;
    let role_id = Uuid::new_v4();

    sqlx::query(
        "INSERT INTO tenant_roles (role_id, tenant_id, role_key, role_label, role_category, permission_level, description, is_active) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, TRUE)"
    )
    .bind(&role_id)
    .bind(tenant_id)
    .bind(&input.role_key)
    .bind(&input.role_label)
    .bind(&input.role_category)
    .bind(input.permission_level)
    .bind(&input.description)
    .execute(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    // Audit log
    let after_state = serde_json::to_value(&input).unwrap_or(serde_json::Value::Null);
    let _ = sqlx::query(
        "INSERT INTO ict_admin_audit (tenant_id, admin_user_hash, action, entity_type, entity_id, after_state) \
         VALUES ($1, $2, 'create_role', 'role', $3, $4)"
    )
    .bind(tenant_id)
    .bind(&auth.user_hash)
    .bind(role_id.to_string())
    .bind(&after_state)
    .execute(&state.pg)
    .await;

    Ok(Json(serde_json::json!({
        "role_id": role_id,
        "status": "created"
    })))
}

pub async fn get_audit_log(
    State(state): State<AppState>,
    auth:         AuthUser,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    let tenant_id = auth.tenant_id.as_deref().ok_or_else(|| AppError::Auth("No tenant context".to_string()))?;

    let rows = sqlx::query(
        "SELECT log_id, admin_user_hash, action, entity_type, entity_id, before_state, after_state, ip_address, created_at \
         FROM ict_admin_audit WHERE tenant_id = $1 ORDER BY created_at DESC LIMIT 100"
    )
    .bind(tenant_id)
    .fetch_all(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let logs = rows.into_iter().map(|row| {
        serde_json::json!({
            "log_id":          row.get::<Uuid, _>("log_id"),
            "admin_user_hash": row.get::<String, _>("admin_user_hash"),
            "action":          row.get::<String, _>("action"),
            "entity_type":     row.get::<String, _>("entity_type"),
            "entity_id":       row.get::<Option<String>, _>("entity_id"),
            "before_state":    row.get::<serde_json::Value, _>("before_state"),
            "after_state":     row.get::<serde_json::Value, _>("after_state"),
            "ip_address":      row.get::<Option<String>, _>("ip_address"),
            "created_at":      row.get::<chrono::DateTime<chrono::Utc>, _>("created_at"),
        })
    }).collect();

    Ok(Json(logs))
}
