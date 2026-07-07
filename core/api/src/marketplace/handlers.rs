use axum::{extract::{State, Path, Query}, Json};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::{AppState, error::AppError, auth::Claims};

#[derive(Debug, Deserialize)]
pub struct MarketplaceQuery {
    pub section:   Option<String>,
    pub category:  Option<String>,
    pub tier:      Option<String>,
    pub search:    Option<String>,
    pub featured:  Option<bool>,
    pub industry:  Option<String>,
    pub item_type: Option<String>,
    pub limit:     Option<i64>,
    pub offset:    Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct MarketplaceItem {
    pub item_id:        Uuid,
    pub slug:           String,
    pub section_id:     String,
    pub category_id:    Option<String>,
    pub item_type:      String,
    pub name:           String,
    pub tagline:        Option<String>,
    pub description:    Option<String>,
    pub icon_url:       Option<String>,
    pub screenshot_urls:Vec<String>,
    pub min_tier:       String,
    pub is_free:        bool,
    pub pricing_model:  String,
    pub price_monthly:  Option<f64>,
    pub price_annual:   Option<f64>,
    pub currency:       String,
    pub developer:      String,
    pub version:        String,
    pub tags:           Vec<String>,
    pub industries:     Vec<String>,
    pub requires_slugs: Vec<String>,
    pub is_featured:    bool,
    pub is_new:         bool,
    pub is_preview:     bool,
    pub is_verified:    bool,
    pub install_count:  i32,
    pub rating_avg:     Option<f32>,
    pub is_activated:   bool,      // For the current user/tenant
    pub activation_status: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct MarketplacePage {
    pub items:       Vec<MarketplaceItem>,
    pub total:       i64,
    pub sections:    Vec<SectionMeta>,
    pub categories:  Vec<CategoryMeta>,
}

#[derive(Debug, Serialize)]
pub struct SectionMeta {
    pub section_id:  String,
    pub label:       String,
    pub description: Option<String>,
    pub icon_name:   Option<String>,
    pub item_count:  i64,
}

#[derive(Debug, Serialize)]
pub struct CategoryMeta {
    pub category_id: String,
    pub section_id:  String,
    pub label:       String,
    pub item_count:  i64,
}

#[derive(Debug, Deserialize)]
pub struct ActivateRequest {
    pub item_slug:   String,
    pub config:      Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
pub struct ConnectMcpRequest {
    pub item_slug:   String,
    pub server_url:  Option<String>,   // override default
    pub api_key:     Option<String>,   // for api_key auth type
    pub oauth_code:  Option<String>,   // for oauth flow
}

pub async fn list_marketplace(
    State(state): State<AppState>,
    claims: Claims,
    Query(params): Query<MarketplaceQuery>,
) -> Result<Json<MarketplacePage>, AppError> {
    let limit  = params.limit.unwrap_or(48).min(100);
    let offset = params.offset.unwrap_or(0);

    // Build dynamic query
    let mut conditions = vec!["mi.is_active = TRUE".to_string()];

    if let Some(ref section) = params.section {
        conditions.push(format!("mi.section_id = '{}'", section.replace('\'', "''")));
    }
    if let Some(ref category) = params.category {
        conditions.push(format!("mi.category_id = '{}'", category.replace('\'', "''")));
    }
    if let Some(ref item_type) = params.item_type {
        conditions.push(format!("mi.item_type = '{}'", item_type.replace('\'', "''")));
    }
    if params.featured.unwrap_or(false) {
        conditions.push("mi.is_featured = TRUE".to_string());
    }
    if let Some(ref search) = params.search {
        let safe = search.replace('\'', "''");
        conditions.push(format!(
            "to_tsvector('english', mi.name || ' ' || COALESCE(mi.tagline,'') || ' ' || COALESCE(mi.description,'')) @@ plainto_tsquery('english', '{}')",
            safe
        ));
    }

    let _where_clause = conditions.join(" AND ");

    let items = sqlx::query!(
        r#"SELECT mi.item_id, mi.slug, mi.section_id, mi.category_id, mi.item_type,
                  mi.name, mi.tagline, mi.description, mi.icon_url, mi.screenshot_urls,
                  mi.min_tier, mi.is_free, mi.pricing_model, mi.price_monthly, mi.price_annual,
                  mi.currency, mi.developer, mi.version, mi.tags, mi.industries,
                  mi.requires_slugs, mi.is_featured, mi.is_new, mi.is_preview,
                  mi.is_verified, mi.install_count, mi.rating_avg,
                  ia.status AS "activation_status?"
           FROM marketplace_items mi
           LEFT JOIN item_activations ia ON ia.item_slug = mi.slug
               AND (ia.user_hash = $1 OR ia.tenant_id = $2)
               AND ia.status = 'active'
           WHERE mi.is_active = TRUE
           ORDER BY mi.is_featured DESC, mi.sort_order, mi.install_count DESC
           LIMIT $3 OFFSET $4"#,
        claims.sub,
        claims.tenant_id,
        limit,
        offset,
    ).fetch_all(&state.pg).await
     .map_err(|e| AppError::Internal(e.to_string()))?;

    let marketplace_items: Vec<MarketplaceItem> = items.into_iter().map(|r| MarketplaceItem {
        item_id:           r.item_id,
        slug:              r.slug,
        section_id:        r.section_id,
        category_id:       r.category_id,
        item_type:         r.item_type,
        name:              r.name,
        tagline:           r.tagline,
        description:       r.description,
        icon_url:          r.icon_url,
        screenshot_urls:   r.screenshot_urls,
        min_tier:          r.min_tier,
        is_free:           r.is_free,
        pricing_model:     r.pricing_model,
        price_monthly:     r.price_monthly,
        price_annual:      r.price_annual,
        currency:          r.currency,
        developer:         r.developer,
        version:           r.version,
        tags:              r.tags,
        industries:        r.industries,
        requires_slugs:    r.requires_slugs,
        is_featured:       r.is_featured,
        is_new:            r.is_new,
        is_preview:        r.is_preview,
        is_verified:       r.is_verified,
        install_count:     r.install_count,
        rating_avg:        r.rating_avg.map(|v| v as f32),
        is_activated:      r.activation_status.is_some(),
        activation_status: r.activation_status,
    }).collect();

    // Get section counts
    let sections = sqlx::query!(
        r#"SELECT ms.section_id, ms.label, ms.description, ms.icon_name,
                  COUNT(mi.item_id) AS item_count
           FROM marketplace_sections ms
           LEFT JOIN marketplace_items mi ON mi.section_id = ms.section_id AND mi.is_active = TRUE
           WHERE ms.is_active = TRUE
           GROUP BY ms.section_id, ms.label, ms.description, ms.icon_name, ms.sort_order
           ORDER BY ms.sort_order"#,
    ).fetch_all(&state.pg).await.unwrap_or_default()
     .into_iter().map(|r| SectionMeta {
         section_id:  r.section_id,
         label:       r.label,
         description: r.description,
         icon_name:   r.icon_name,
         item_count:  r.item_count.unwrap_or(0),
     }).collect();

    let categories = sqlx::query!(
        r#"SELECT mc.category_id, mc.section_id, mc.label,
                  COUNT(mi.item_id) AS item_count
           FROM marketplace_categories mc
           LEFT JOIN marketplace_items mi ON mi.category_id = mc.category_id AND mi.is_active = TRUE
           GROUP BY mc.category_id, mc.section_id, mc.label, mc.sort_order
           ORDER BY mc.sort_order"#,
    ).fetch_all(&state.pg).await.unwrap_or_default()
     .into_iter().map(|r| CategoryMeta {
         category_id: r.category_id,
         section_id:  r.section_id,
         label:       r.label,
         item_count:  r.item_count.unwrap_or(0),
     }).collect();

    Ok(Json(MarketplacePage {
        items:      marketplace_items,
        total:      0,  // count query omitted for brevity
        sections,
        categories,
    }))
}

pub async fn activate_item(
    State(state): State<AppState>,
    claims: Claims,
    Json(req): Json<ActivateRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    // Check item exists and tier is sufficient
    let item = sqlx::query!(
        "SELECT slug, min_tier, item_type, is_preview, requires_slugs FROM marketplace_items WHERE slug = $1 AND is_active = TRUE",
        req.item_slug,
    ).fetch_optional(&state.pg).await
     .map_err(|e| AppError::Internal(e.to_string()))?
     .ok_or_else(|| AppError::NotFound("Item not found".to_string()))?;

    if item.is_preview {
        return Err(AppError::Validation("This item is not yet available".to_string()));
    }

    // Check tier access
    let tier_rank = |t: &str| match t { "personal" => 1, "business" => 2, "institutional" => 3, _ => 0 };
    if tier_rank(&claims.tier) < tier_rank(&item.min_tier) {
        return Err(AppError::Auth("Unauthorized tier access".to_string()));
    }

    // Check dependencies are activated
    for dep in &item.requires_slugs {
        let dep_active = sqlx::query_scalar!(
            "SELECT 1 FROM item_activations WHERE item_slug = $1 AND (user_hash = $2 OR tenant_id = $3) AND status = 'active'",
            dep, claims.sub, claims.tenant_id,
        ).fetch_optional(&state.pg).await.unwrap_or(None);

        if dep_active.is_none() {
            return Err(AppError::Validation(format!("Required dependency '{}' is not activated", dep)));
        }
    }

    // Activate
    let activation_id: Uuid = sqlx::query_scalar!(
        r#"INSERT INTO item_activations (item_slug, user_hash, tenant_id, activated_by, config)
           VALUES ($1, $2, $3, $4, $5)
           ON CONFLICT DO NOTHING
           RETURNING activation_id"#,
        req.item_slug,
        if claims.tenant_id.is_none() { Some(&claims.sub) } else { None },
        claims.tenant_id.as_deref(),
        claims.sub,
        req.config.unwrap_or(serde_json::json!({})),
    ).fetch_optional(&state.pg).await
     .map_err(|e| AppError::Internal(e.to_string()))?
     .ok_or_else(|| AppError::Validation("Already activated".to_string()))?;

    // Increment install count
    let _ = sqlx::query!(
        "UPDATE marketplace_items SET install_count = install_count + 1 WHERE slug = $1",
        req.item_slug,
    ).execute(&state.pg).await;

    // Invalidate tool availability cache
    if let Ok(mut conn) = state.redis.get().await {
        let cache_key = format!("tools:{}:{}", claims.sub, claims.tenant_id.as_deref().unwrap_or(""));
        let _: () = deadpool_redis::redis::cmd("DEL").arg(&cache_key).query_async(&mut conn).await.unwrap_or(());
    }

    Ok(Json(serde_json::json!({
        "activated":      true,
        "activation_id":  activation_id,
        "item_slug":      req.item_slug,
        "message":        "Item activated successfully. It is now available in your tools.",
    })))
}

pub async fn deactivate_item(
    State(state): State<AppState>,
    claims: Claims,
    Path(slug): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    sqlx::query!(
        "UPDATE item_activations SET status = 'cancelled', updated_at = NOW()
         WHERE item_slug = $1 AND (user_hash = $2 OR tenant_id = $3) AND status = 'active'",
        slug, claims.sub, claims.tenant_id,
    ).execute(&state.pg).await
     .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({"deactivated": true, "slug": slug})))
}

pub async fn get_activated_items(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    let rows = sqlx::query!(
        r#"SELECT mi.slug, mi.name, mi.item_type, mi.section_id, mi.icon_url,
                  ia.status, ia.activated_at, ia.config
           FROM item_activations ia
           JOIN marketplace_items mi ON mi.slug = ia.item_slug
           WHERE (ia.user_hash = $1 OR ia.tenant_id = $2) AND ia.status = 'active'
           ORDER BY ia.activated_at DESC"#,
        claims.sub, claims.tenant_id,
    ).fetch_all(&state.pg).await
     .map_err(|e| AppError::Internal(e.to_string()))?;

    let items: Vec<serde_json::Value> = rows.into_iter().map(|r| serde_json::json!({
        "slug":         r.slug,
        "name":         r.name,
        "item_type":    r.item_type,
        "section_id":   r.section_id,
        "icon_url":     r.icon_url,
        "status":       r.status,
        "activated_at": r.activated_at,
    })).collect();

    Ok(Json(items))
}

/// Middleware helper: check if a tool slug is activated for the current user/tenant
pub async fn check_tool_access(
    tool_slug:  &str,
    user_hash:  &str,
    tenant_id:  Option<&str>,
    _user_tier:  &str,
    pg:         &sqlx::PgPool,
    redis:      &deadpool_redis::Pool,
) -> bool {
    let cache_key = format!("toolaccess:{}:{}:{}", user_hash, tenant_id.unwrap_or(""), tool_slug);

    // Redis cache check
    if let Ok(mut conn) = redis.get().await {
        if let Ok(cached) = deadpool_redis::redis::cmd("GET")
            .arg(&cache_key)
            .query_async::<_, Option<String>>(&mut conn).await {
            if let Some(v) = cached {
                return v == "1";
            }
        }
    }

    // DB check
    let result = sqlx::query_scalar!(
        r#"SELECT 1 FROM item_activations ia
           JOIN marketplace_items mi ON mi.slug = ia.item_slug
           WHERE ia.item_slug = $1
             AND (ia.user_hash = $2 OR ia.tenant_id = $3)
             AND ia.status = 'active'"#,
        tool_slug, user_hash, tenant_id,
    ).fetch_optional(pg).await.ok().flatten().is_some();

    // Cache result for 5 min
    if let Ok(mut conn) = redis.get().await {
        let _: () = deadpool_redis::redis::cmd("SETEX")
            .arg(&cache_key)
            .arg(300)
            .arg(if result { "1" } else { "0" })
            .query_async(&mut conn).await.unwrap_or(());
    }

    result
}

// MCP connection management
pub async fn connect_mcp(
    State(state): State<AppState>,
    claims: Claims,
    Json(req): Json<ConnectMcpRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    let item = sqlx::query!(
        "SELECT slug, name, mcp_server_url, mcp_auth_type FROM marketplace_items WHERE slug = $1 AND item_type = 'mcp'",
        req.item_slug,
    ).fetch_optional(&state.pg).await
     .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?
     .ok_or_else(|| AppError::NotFound("Item not found".to_string()))?;

    let server_url = req.server_url
        .or(item.mcp_server_url)
        .ok_or_else(|| AppError::Validation("Server URL required".to_string()))?;

    // Discover tools from MCP server
    let discovered = discover_mcp_tools(&server_url).await.unwrap_or_default();

    let connection_id: Uuid = sqlx::query_scalar!(
        r#"INSERT INTO mcp_connections
           (item_slug, user_hash, tenant_id, server_url, server_name, auth_type, api_key_ref, discovered_tools)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
           ON CONFLICT DO NOTHING
           RETURNING connection_id"#,
        req.item_slug,
        if claims.tenant_id.is_none() { Some(&claims.sub) } else { None },
        claims.tenant_id.as_deref(),
        server_url,
        item.name,
        item.mcp_auth_type.unwrap_or_else(|| "none".to_string()),
        req.api_key,
        serde_json::json!(discovered),
    ).fetch_optional(&state.pg).await
     .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?

     .ok_or_else(|| AppError::Validation("Already connected".to_string()))?;

    Ok(Json(serde_json::json!({
        "connected":       true,
        "connection_id":   connection_id,
        "server_name":     item.name,
        "tools_discovered":discovered.len(),
    })))
}

async fn discover_mcp_tools(server_url: &str) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error>> {
    // Call MCP server's tools/list endpoint
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()?;
    let resp = client.post(format!("{}/mcp", server_url))
        .json(&serde_json::json!({"jsonrpc":"2.0","method":"tools/list","id":1}))
        .send().await?;
    let data: serde_json::Value = resp.json().await?;
    Ok(data["result"]["tools"].as_array().cloned().unwrap_or_default())
}
