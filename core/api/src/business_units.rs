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
    claims: Claims,
    Path(unit_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    // Scoped to the caller's tenant: without this any authenticated user could deactivate any tenant's unit by id.
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let done = sqlx::query!("UPDATE business_units SET is_active = FALSE WHERE unit_id = $1 AND tenant_id = $2", unit_id, tenant_id)
        .execute(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    if done.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("business unit {} not found", unit_id)));
    }
    Ok(Json(serde_json::json!({ "unit_id": unit_id, "status": "deactivated" })))
}

#[derive(Debug, Deserialize)]
pub struct UpdateUnitPayload {
    pub name:           Option<String>,
    pub unit_type:      Option<String>,
    pub parent_unit_id: Option<Uuid>, // Some(uuid) = move, explicit null handled by caller omitting the field
}

/// Real rename/retype/move — the missing half of "branch management"
/// (create+list+deactivate alone can't restructure an org over time).
/// A move validates two real invariants: same tenant (already enforced
/// by create_unit, re-checked here) and no cycle — a unit can't become
/// its own ancestor, which the recursive CTE below detects for real
/// rather than trusting the caller.
pub async fn update_unit(
    State(state): State<AppState>,
    claims: Claims,
    Path(unit_id): Path<Uuid>,
    Json(payload): Json<UpdateUnitPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());

    if let Some(parent_id) = payload.parent_unit_id {
        if parent_id == unit_id {
            return Err(AppError::Validation("a unit cannot be its own parent".to_string()));
        }
        let parent_ok = sqlx::query_scalar!(
            "SELECT EXISTS(SELECT 1 FROM business_units WHERE unit_id = $1 AND tenant_id = $2)",
            parent_id, tenant_id,
        ).fetch_one(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
        if !parent_ok.unwrap_or(false) {
            return Err(AppError::Validation("parent_unit_id does not belong to this tenant".to_string()));
        }

        // Cycle check: walk parent_id's ancestor chain - if unit_id
        // appears in it, this move would create a loop.
        let would_cycle = sqlx::query_scalar!(
            r#"WITH RECURSIVE ancestors AS (
                 SELECT unit_id, parent_unit_id FROM business_units WHERE unit_id = $1
                 UNION ALL
                 SELECT bu.unit_id, bu.parent_unit_id FROM business_units bu
                 JOIN ancestors a ON bu.unit_id = a.parent_unit_id
               )
               SELECT EXISTS(SELECT 1 FROM ancestors WHERE unit_id = $2)"#,
            parent_id, unit_id,
        ).fetch_one(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
        if would_cycle.unwrap_or(false) {
            return Err(AppError::Validation("this move would create a cycle in the business unit hierarchy".to_string()));
        }
    }

    sqlx::query!(
        r#"UPDATE business_units SET
             name = COALESCE($1, name),
             unit_type = COALESCE($2, unit_type),
             parent_unit_id = COALESCE($3, parent_unit_id)
           WHERE unit_id = $4 AND tenant_id = $5"#,
        payload.name, payload.unit_type, payload.parent_unit_id, unit_id, tenant_id,
    ).execute(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({ "unit_id": unit_id, "status": "updated" })))
}

#[derive(Debug, serde::Serialize)]
pub struct UnitTreeNode {
    pub unit_id:   Uuid,
    pub name:      String,
    pub unit_type: String,
    pub depth:     i32,
    pub path:      Vec<String>,
}

/// Real recursive hierarchy walk (WITH RECURSIVE, not N+1 application
/// queries) - "branch management" needs to show the actual tree, not
/// just a flat list a caller has to reassemble client-side.
pub async fn get_unit_tree(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<Json<Vec<UnitTreeNode>>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let rows = sqlx::query!(
        r#"WITH RECURSIVE tree AS (
             SELECT unit_id, name, unit_type, parent_unit_id, 0 AS depth, ARRAY[name] AS path
             FROM business_units WHERE tenant_id = $1 AND parent_unit_id IS NULL AND is_active
             UNION ALL
             SELECT bu.unit_id, bu.name, bu.unit_type, bu.parent_unit_id, t.depth + 1, t.path || bu.name
             FROM business_units bu
             JOIN tree t ON bu.parent_unit_id = t.unit_id
             WHERE bu.is_active
           )
           SELECT unit_id as "unit_id!", name as "name!", unit_type as "unit_type!", depth, path FROM tree ORDER BY path"#,
        tenant_id,
    ).fetch_all(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| UnitTreeNode {
        unit_id: r.unit_id, name: r.name, unit_type: r.unit_type,
        depth: r.depth.unwrap_or(0), path: r.path.unwrap_or_default(),
    }).collect()))
}

#[derive(Debug, Deserialize)]
pub struct AssignMemberPayload {
    pub user_hash:    String,
    pub role_in_unit: Option<String>,
}

/// Real membership assignment — the part that makes this "branch
/// management" rather than just an org-chart drawing tool.
pub async fn assign_member(
    State(state): State<AppState>,
    claims: Claims,
    Path(unit_id): Path<Uuid>,
    Json(payload): Json<AssignMemberPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let unit_ok = sqlx::query_scalar!(
        "SELECT EXISTS(SELECT 1 FROM business_units WHERE unit_id = $1 AND tenant_id = $2)",
        unit_id, tenant_id,
    ).fetch_one(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    if !unit_ok.unwrap_or(false) {
        return Err(AppError::NotFound(format!("business unit {} not found", unit_id)));
    }

    let role = payload.role_in_unit.unwrap_or_else(|| "member".to_string());
    sqlx::query!(
        r#"INSERT INTO business_unit_members (unit_id, user_hash, role_in_unit)
           VALUES ($1, $2, $3)
           ON CONFLICT (unit_id, user_hash) DO UPDATE SET role_in_unit = EXCLUDED.role_in_unit"#,
        unit_id, payload.user_hash, role,
    ).execute(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({ "unit_id": unit_id, "user_hash": payload.user_hash, "status": "assigned" })))
}

/// 404 unless the unit belongs to the caller's tenant (404, not 403, so unit ids of other tenants are not confirmable).
async fn require_own_unit(state: &AppState, claims: &Claims, unit_id: Uuid) -> Result<(), AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let ok = sqlx::query_scalar!(
        "SELECT EXISTS(SELECT 1 FROM business_units WHERE unit_id = $1 AND tenant_id = $2)",
        unit_id, tenant_id,
    ).fetch_one(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    if ok.unwrap_or(false) { Ok(()) } else { Err(AppError::NotFound(format!("business unit {} not found", unit_id))) }
}

pub async fn remove_member(
    State(state): State<AppState>,
    claims: Claims,
    Path((unit_id, user_hash)): Path<(Uuid, String)>,
) -> Result<Json<serde_json::Value>, AppError> {
    require_own_unit(&state, &claims, unit_id).await?;
    sqlx::query!(
        "DELETE FROM business_unit_members WHERE unit_id = $1 AND user_hash = $2",
        unit_id, user_hash,
    ).execute(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    Ok(Json(serde_json::json!({ "unit_id": unit_id, "user_hash": user_hash, "status": "removed" })))
}

pub async fn list_unit_members(
    State(state): State<AppState>,
    claims: Claims,
    Path(unit_id): Path<Uuid>,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    require_own_unit(&state, &claims, unit_id).await?;
    let rows = sqlx::query!(
        "SELECT user_hash, role_in_unit, assigned_at FROM business_unit_members WHERE unit_id = $1 ORDER BY assigned_at",
        unit_id,
    ).fetch_all(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| serde_json::json!({
        "user_hash": r.user_hash, "role_in_unit": r.role_in_unit, "assigned_at": r.assigned_at,
    })).collect()))
}
