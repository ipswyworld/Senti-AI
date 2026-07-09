// core/api/src/business_units.rs
// Track 2 Wave 5: Business Units / Branch Management — extends the
// existing tenant/org model (core/api/src/enterprise/) with a
// parent-child business-unit hierarchy under one tenant.
use axum::extract::{State, Path};
use axum::Json;
use serde::Deserialize;
use uuid::Uuid;
use crate::{AppState, error::AppError, auth::Claims};

#[derive(Debug, Deserialize)]
pub struct CreateUnitPayload {
    pub name:           String,
    pub unit_type:      Option<String>,
    pub parent_unit_id: Option<Uuid>,
}

pub async fn create_unit(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<CreateUnitPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let unit_id = Uuid::new_v4();
    let unit_type = payload.unit_type.unwrap_or_else(|| "branch".to_string());

    // A parent unit, if given, must belong to the same tenant — prevents
    // accidentally (or maliciously) nesting a unit under another
    // tenant's hierarchy.
    if let Some(parent_id) = payload.parent_unit_id {
        let parent_ok = sqlx::query_scalar!(
            "SELECT EXISTS(SELECT 1 FROM business_units WHERE unit_id = $1 AND tenant_id = $2)",
            parent_id, tenant_id,
        ).fetch_one(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
        if !parent_ok.unwrap_or(false) {
            return Err(AppError::Validation("parent_unit_id does not belong to this tenant".to_string()));
        }
    }

    sqlx::query!(
        r#"INSERT INTO business_units (unit_id, tenant_id, parent_unit_id, name, unit_type)
           VALUES ($1, $2, $3, $4, $5)"#,
        unit_id, tenant_id, payload.parent_unit_id, payload.name, unit_type,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({ "unit_id": unit_id, "status": "created" })))
}

pub async fn list_units(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let rows = sqlx::query!(
        r#"SELECT unit_id, parent_unit_id, name, unit_type, is_active
           FROM business_units WHERE tenant_id = $1 ORDER BY name ASC"#,
        tenant_id,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| serde_json::json!({
        "unit_id": r.unit_id, "parent_unit_id": r.parent_unit_id, "name": r.name,
        "unit_type": r.unit_type, "is_active": r.is_active,
    })).collect()))
}

pub async fn deactivate_unit(
    State(state): State<AppState>,
    _claims: Claims,
    Path(unit_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    sqlx::query!("UPDATE business_units SET is_active = FALSE WHERE unit_id = $1", unit_id)
        .execute(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    Ok(Json(serde_json::json!({ "unit_id": unit_id, "status": "deactivated" })))
}
