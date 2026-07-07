use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;
use crate::error::AppError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoadedPortalConfig {
    pub config_id:            Uuid,
    pub config_name:          String,
    pub role_label:           String,
    pub default_mode:         String,
    pub left_panel:           serde_json::Value,
    pub right_panel:          serde_json::Value,
    pub chat_config:          serde_json::Value,
    pub allowed_tool_slugs:   Vec<String>,
    pub allowed_data_sources: Vec<String>,
    pub pinned_slugs:         Vec<String>,
    pub widget_layout:        Vec<serde_json::Value>,
    pub branding:             TenantBranding,
    pub activated_tools:      Vec<ActivatedTool>,
    pub mcp_connections:      Vec<McpConnectionMeta>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TenantBranding {
    pub display_name:    String,
    pub short_name:      Option<String>,
    pub logo_url:        Option<String>,
    pub primary_color:   String,
    pub secondary_color: Option<String>,
    pub accent_color:    Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivatedTool {
    pub slug:      String,
    pub name:      String,
    pub item_type: String,
    pub icon_url:  Option<String>,
    pub category:  Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpConnectionMeta {
    pub connection_id:  Uuid,
    pub server_name:    String,
    pub item_slug:      String,
    pub is_active:      bool,
    pub tools_count:    usize,
}

/// Load complete portal configuration for an institutional user.
/// Called once at login, result cached in Redis for session duration.
pub async fn load_portal_config(
    user_hash: &str,
    tenant_id: &str,
    pg:        &PgPool,
) -> Result<Option<LoadedPortalConfig>, AppError> {
    // 1. Find user's portal assignment
    let assignment = sqlx::query!(
        r#"SELECT upa.config_id FROM user_portal_assignments upa
           WHERE upa.user_hash = $1 AND upa.tenant_id = $2 AND upa.is_active = TRUE
           LIMIT 1"#,
        user_hash, tenant_id,
    ).fetch_optional(pg).await
     .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    let config_id = match assignment {
        Some(a) => a.config_id,
        None    => return Ok(None),
    };

    // 2. Load portal config
    let config = sqlx::query!(
        r#"SELECT config_id, config_name, role_label, default_mode,
                  left_panel_config, right_panel_config, chat_config,
                  allowed_tool_slugs, allowed_data_sources,
                  pinned_workflow_slugs, widget_layout
           FROM portal_configs WHERE config_id = $1 AND is_active = TRUE"#,
        config_id,
    ).fetch_optional(pg).await
     .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    let config = match config { Some(c) => c, None => return Ok(None) };

    // 3. Load tenant branding
    let branding = sqlx::query!(
        "SELECT display_name, short_name, logo_url, primary_color, secondary_color, accent_color
         FROM tenant_branding WHERE tenant_id = $1",
        tenant_id,
    ).fetch_optional(pg).await
     .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    let branding = match branding {
        Some(b) => TenantBranding {
            display_name:    b.display_name,
            short_name:      b.short_name,
            logo_url:        b.logo_url,
            primary_color:   b.primary_color,
            secondary_color: b.secondary_color,
            accent_color:    b.accent_color,
        },
        None => TenantBranding {
            display_name:    "Senti AI".to_string(),
            short_name:      None,
            logo_url:        None,
            primary_color:   "#C8A000".to_string(),
            secondary_color: None,
            accent_color:    None,
        },
    };

    // 4. Load activated tools filtered to allowed_tool_slugs from portal config
    let allowed = &config.allowed_tool_slugs;
    let activated_tools = if allowed.is_empty() {
        vec![]
    } else {
        sqlx::query!(
            r#"SELECT mi.slug, mi.name, mi.item_type, mi.icon_url, mi.category_id
               FROM item_activations ia
               JOIN marketplace_items mi ON mi.slug = ia.item_slug
               WHERE ia.tenant_id = $1 AND ia.status = 'active'
                 AND mi.slug = ANY($2)"#,
            tenant_id,
            allowed as &Vec<String>,
        ).fetch_all(pg).await
         .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?
         .into_iter().map(|r| ActivatedTool {
             slug:      r.slug,
             name:      r.name,
             item_type: r.item_type,
             icon_url:  r.icon_url,
             category:  r.category_id,
         }).collect()
    };

    // 5. Load MCP connections for tenant
    let mcp_connections = sqlx::query!(
        r#"SELECT connection_id, server_name, item_slug, is_active, discovered_tools
           FROM mcp_connections WHERE tenant_id = $1 AND is_active = TRUE"#,
        tenant_id,
    ).fetch_all(pg).await.unwrap_or_default()
     .into_iter().map(|r| McpConnectionMeta {
         connection_id: r.connection_id,
         server_name:   r.server_name,
         item_slug:     r.item_slug,
         is_active:     r.is_active,
         tools_count:   r.discovered_tools.as_array().map(|a: &Vec<serde_json::Value>| a.len()).unwrap_or(0),
     }).collect();

    Ok(Some(LoadedPortalConfig {
        config_id:            config.config_id,
        config_name:          config.config_name,
        role_label:           config.role_label,
        default_mode:         config.default_mode,
        left_panel:           config.left_panel_config,
        right_panel:          config.right_panel_config,
        chat_config:          config.chat_config,
        allowed_tool_slugs:   config.allowed_tool_slugs,
        allowed_data_sources: config.allowed_data_sources,
        pinned_slugs:         config.pinned_workflow_slugs,
        widget_layout:        config.widget_layout
            .as_array().cloned().unwrap_or_default(),
        branding,
        activated_tools,
        mcp_connections,
    }))
}

// Route: GET /api/v2/institutional/portal-config
pub async fn get_my_portal_config(
    axum::extract::State(state): axum::extract::State<crate::AppState>,
    claims: crate::auth::Claims,
) -> Result<axum::Json<Option<LoadedPortalConfig>>, AppError> {
    let tenant_id = claims.tenant_id
        .ok_or(AppError::Auth("No tenant context".to_string()))?;

    // Check Redis cache first
    let cache_key = format!("portal:{}:{}", claims.sub, tenant_id);
    if let Ok(mut conn) = state.redis.get().await {
        if let Ok(cached) = deadpool_redis::redis::cmd("GET")
            .arg(&cache_key)
            .query_async::<_, Option<String>>(&mut conn).await {
            if let Some(json) = cached {
                if let Ok(config) = serde_json::from_str::<Option<LoadedPortalConfig>>(&json) {
                    return Ok(axum::Json(config));
                }
            }
        }
    }

    let config = load_portal_config(&claims.sub, &tenant_id, &state.pg).await?;

    // Cache for 10 minutes (invalidated when ICT admin makes changes)
    if let Ok(mut conn) = state.redis.get().await {
        if let Ok(json) = serde_json::to_string(&config) {
            let _: () = deadpool_redis::redis::cmd("SETEX")
                .arg(&cache_key).arg(600).arg(json)
                .query_async(&mut conn).await.unwrap_or(());
        }
    }

    Ok(axum::Json(config))
}
