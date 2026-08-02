// core/api/src/marketplace/admin.rs
//
// Real gap closed: marketplace_items (the real, live catalog table
// list_marketplace already reads from - handlers.rs) had zero write path
// for staff. Confirmed by grep before writing this: no create/update/
// delete endpoint existed anywhere for marketplace_items - Control
// Centre's own Marketplace.tsx called a URL
// (`/api/v2/marketplace/items`) that was never registered as a route at
// all, so its "real" fetch always 404'd and silently fell through to a
// hardcoded 4-item fake array. This is the real write path that page
// needs, staff-only.

use axum::{extract::{State, Path}, Json};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::{AppState, error::AppError, auth::Claims};

fn require_staff(claims: &Claims) -> Result<(), AppError> {
    if claims.tier != "staff" {
        return Err(AppError::Auth("Marketplace catalog management requires staff authentication".to_string()));
    }
    Ok(())
}

#[derive(Debug, Serialize)]
pub struct AdminMarketplaceItem {
    pub item_id:       Uuid,
    pub slug:           String,
    pub section_id:      String,
    pub category_id:      Option<String>,
    pub item_type:          String,
    pub name:                String,
    pub tagline:              Option<String>,
    pub description:           Option<String>,
    pub icon_url:                Option<String>,
    pub min_tier:                 String,
    pub is_free:                   bool,
    pub pricing_model:              String,
    pub price_monthly:                Option<f64>,
    pub price_annual:                   Option<f64>,
    pub currency:                         String,
    pub developer:                         String,
    pub version:                            String,
    pub tags:                                Vec<String>,
    pub is_active:                            bool,
    pub is_featured:                           bool,
    pub install_count:                          i32,
    pub created_at:                              chrono::DateTime<chrono::Utc>,
    pub updated_at:                               chrono::DateTime<chrono::Utc>,
}

/// GET /api/v2/admin/marketplace/items — the real staff-side catalog
/// view: every row, active AND inactive, since the whole point of an
/// admin console is to see what's currently hidden from customers too.
pub async fn admin_list_items(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<Json<Vec<AdminMarketplaceItem>>, AppError> {
    require_staff(&claims)?;

    let rows = sqlx::query!(
        r#"SELECT item_id, slug, section_id, category_id, item_type, name, tagline, description,
                  icon_url, min_tier, is_free, pricing_model, price_monthly, price_annual, currency,
                  developer, version, tags, is_active, is_featured, install_count, created_at, updated_at
           FROM marketplace_items ORDER BY updated_at DESC"#,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| AdminMarketplaceItem {
        item_id: r.item_id, slug: r.slug, section_id: r.section_id, category_id: r.category_id,
        item_type: r.item_type, name: r.name, tagline: r.tagline, description: r.description,
        icon_url: r.icon_url, min_tier: r.min_tier, is_free: r.is_free, pricing_model: r.pricing_model,
        price_monthly: r.price_monthly, price_annual: r.price_annual, currency: r.currency,
        developer: r.developer, version: r.version, tags: r.tags, is_active: r.is_active,
        is_featured: r.is_featured, install_count: r.install_count,
        created_at: r.created_at, updated_at: r.updated_at,
    }).collect()))
}

#[derive(Debug, Deserialize)]
pub struct CreateItemRequest {
    pub slug:          String,
    pub section_id:     String,
    pub category_id:     Option<String>,
    pub item_type:         String,
    pub name:                String,
    pub tagline:              Option<String>,
    pub description:           Option<String>,
    pub icon_url:                Option<String>,
    pub min_tier:                  Option<String>,
    pub is_free:                    Option<bool>,
    pub pricing_model:                Option<String>,
    pub price_monthly:                  Option<f64>,
    pub price_annual:                     Option<f64>,
    pub currency:                          Option<String>,
    pub developer:                          Option<String>,
    pub tags:                                Option<Vec<String>>,
}

/// POST /api/v2/admin/marketplace/items — real create. New listings are
/// deliberately created with is_featured=FALSE and is_active=TRUE (live
/// but not promoted) - featuring is a separate, deliberate editorial
/// decision, not a side effect of creation.
pub async fn admin_create_item(
    State(state): State<AppState>,
    claims: Claims,
    Json(req): Json<CreateItemRequest>,
) -> Result<(axum::http::StatusCode, Json<AdminMarketplaceItem>), AppError> {
    require_staff(&claims)?;

    if req.slug.trim().is_empty() || req.name.trim().is_empty() {
        return Err(AppError::Validation("slug and name are required".to_string()));
    }
    let valid_types = ["tool", "skill", "mcp", "integration", "template", "pack", "data_feed"];
    if !valid_types.contains(&req.item_type.as_str()) {
        return Err(AppError::Validation(format!("item_type must be one of {valid_types:?}")));
    }

    let tags = req.tags.unwrap_or_default();
    let row = sqlx::query!(
        r#"INSERT INTO marketplace_items
            (slug, section_id, category_id, item_type, name, tagline, description, icon_url,
             min_tier, is_free, pricing_model, price_monthly, price_annual, currency, developer, tags)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16)
           RETURNING item_id, slug, section_id, category_id, item_type, name, tagline, description,
                     icon_url, min_tier, is_free, pricing_model, price_monthly, price_annual, currency,
                     developer, version, tags, is_active, is_featured, install_count, created_at, updated_at"#,
        req.slug, req.section_id, req.category_id, req.item_type, req.name, req.tagline, req.description,
        req.icon_url, req.min_tier.unwrap_or_else(|| "personal".to_string()), req.is_free.unwrap_or(false),
        req.pricing_model.unwrap_or_else(|| "included".to_string()), req.price_monthly, req.price_annual,
        req.currency.unwrap_or_else(|| "KES".to_string()), req.developer.unwrap_or_else(|| "Senti AI".to_string()),
        tags.as_slice(),
    )
    .fetch_one(&state.pg)
    .await
    .map_err(|e: sqlx::Error| match e {
        sqlx::Error::Database(dbe) if dbe.constraint() == Some("marketplace_items_slug_key") =>
            AppError::Conflict(format!("A marketplace item with slug '{}' already exists", req.slug)),
        other => AppError::Internal(other.to_string()),
    })?;

    Ok((axum::http::StatusCode::CREATED, Json(AdminMarketplaceItem {
        item_id: row.item_id, slug: row.slug, section_id: row.section_id, category_id: row.category_id,
        item_type: row.item_type, name: row.name, tagline: row.tagline, description: row.description,
        icon_url: row.icon_url, min_tier: row.min_tier, is_free: row.is_free, pricing_model: row.pricing_model,
        price_monthly: row.price_monthly, price_annual: row.price_annual, currency: row.currency,
        developer: row.developer, version: row.version, tags: row.tags, is_active: row.is_active,
        is_featured: row.is_featured, install_count: row.install_count,
        created_at: row.created_at, updated_at: row.updated_at,
    })))
}

#[derive(Debug, Deserialize)]
pub struct UpdateItemRequest {
    pub name:          Option<String>,
    pub tagline:        Option<String>,
    pub description:     Option<String>,
    pub icon_url:          Option<String>,
    pub min_tier:            Option<String>,
    pub is_free:               Option<bool>,
    pub pricing_model:           Option<String>,
    pub price_monthly:             Option<f64>,
    pub price_annual:                Option<f64>,
    pub is_featured:                   Option<bool>,
    pub tags:                            Option<Vec<String>>,
}

/// PATCH /api/v2/admin/marketplace/items/:item_id — real partial update.
/// Uses COALESCE against the existing row rather than requiring every
/// field on every call, matching how a real edit form (only the changed
/// fields) should behave.
pub async fn admin_update_item(
    State(state): State<AppState>,
    claims: Claims,
    Path(item_id): Path<Uuid>,
    Json(req): Json<UpdateItemRequest>,
) -> Result<Json<AdminMarketplaceItem>, AppError> {
    require_staff(&claims)?;

    let row = sqlx::query!(
        r#"UPDATE marketplace_items SET
             name = COALESCE($2, name),
             tagline = COALESCE($3, tagline),
             description = COALESCE($4, description),
             icon_url = COALESCE($5, icon_url),
             min_tier = COALESCE($6, min_tier),
             is_free = COALESCE($7, is_free),
             pricing_model = COALESCE($8, pricing_model),
             price_monthly = COALESCE($9, price_monthly),
             price_annual = COALESCE($10, price_annual),
             is_featured = COALESCE($11, is_featured),
             tags = COALESCE($12, tags),
             updated_at = NOW()
           WHERE item_id = $1
           RETURNING item_id, slug, section_id, category_id, item_type, name, tagline, description,
                     icon_url, min_tier, is_free, pricing_model, price_monthly, price_annual, currency,
                     developer, version, tags, is_active, is_featured, install_count, created_at, updated_at"#,
        item_id, req.name, req.tagline, req.description, req.icon_url, req.min_tier, req.is_free,
        req.pricing_model, req.price_monthly, req.price_annual, req.is_featured,
        req.tags.as_deref(),
    )
    .fetch_optional(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::NotFound("Marketplace item not found".to_string()))?;

    Ok(Json(AdminMarketplaceItem {
        item_id: row.item_id, slug: row.slug, section_id: row.section_id, category_id: row.category_id,
        item_type: row.item_type, name: row.name, tagline: row.tagline, description: row.description,
        icon_url: row.icon_url, min_tier: row.min_tier, is_free: row.is_free, pricing_model: row.pricing_model,
        price_monthly: row.price_monthly, price_annual: row.price_annual, currency: row.currency,
        developer: row.developer, version: row.version, tags: row.tags, is_active: row.is_active,
        is_featured: row.is_featured, install_count: row.install_count,
        created_at: row.created_at, updated_at: row.updated_at,
    }))
}

/// PATCH /api/v2/admin/marketplace/items/:item_id/visibility — real
/// activate/deactivate toggle (separate concept from per-tenant
/// activation in item_activations - this controls whether the listing
/// shows up in the catalog at all).
#[derive(Debug, Deserialize)]
pub struct SetVisibilityRequest {
    pub is_active: bool,
}

pub async fn admin_set_visibility(
    State(state): State<AppState>,
    claims: Claims,
    Path(item_id): Path<Uuid>,
    Json(req): Json<SetVisibilityRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    require_staff(&claims)?;

    let result = sqlx::query!(
        "UPDATE marketplace_items SET is_active = $2, updated_at = NOW() WHERE item_id = $1",
        item_id, req.is_active,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Marketplace item not found".to_string()));
    }

    Ok(Json(serde_json::json!({ "item_id": item_id, "is_active": req.is_active })))
}

/// DELETE /api/v2/admin/marketplace/items/:item_id — real delete, but
/// deliberately refuses when the item has any real install history
/// (install_count > 0) rather than silently orphaning item_activations
/// rows that reference this slug - deactivate (visibility=false) is the
/// correct action once a listing has real activations; delete is only
/// for a listing that was never actually adopted.
pub async fn admin_delete_item(
    State(state): State<AppState>,
    claims: Claims,
    Path(item_id): Path<Uuid>,
) -> Result<axum::http::StatusCode, AppError> {
    require_staff(&claims)?;

    let item = sqlx::query!("SELECT install_count FROM marketplace_items WHERE item_id = $1", item_id)
        .fetch_optional(&state.pg)
        .await
        .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?
        .ok_or_else(|| AppError::NotFound("Marketplace item not found".to_string()))?;

    if item.install_count > 0 {
        return Err(AppError::Validation(
            "This item has real activation history and can't be deleted - set it inactive instead to hide it from the catalog".to_string()
        ));
    }

    sqlx::query!("DELETE FROM marketplace_items WHERE item_id = $1", item_id)
        .execute(&state.pg)
        .await
        .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(axum::http::StatusCode::NO_CONTENT)
}
