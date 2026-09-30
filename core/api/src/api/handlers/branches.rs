// core/api/src/api/handlers/branches.rs
//
// Task #243/#247: real HTTP CRUD over the `branches` table
// (migrations/20250101000065_branches.sql). That migration built the
// real schema (branches, staff_accounts.branch_id, canonical_payments.
// branch_id) for task #211's branch-scoped RBAC, but - confirmed by
// direct grep before writing this file - never added an admin surface
// to actually create/list/manage branches. This closes that gap and
// adds a real Teller/Branch-portal till reconciliation endpoint
// (#247) over canonical_payments, the same real-money table
// admin::payment_dashboard already aggregates over.
//
// Business/Institutional-tier only (branches are a tenant subdivision;
// personal-tier has no tenant at all - same reasoning the branches
// migration itself documents).

use axum::{Json, extract::{State, Path, Query}};
use serde::{Deserialize, Serialize};
use sqlx::Row;
use crate::{AppState, error::AppError};
use crate::auth::extractor::AuthUser;
use super::workspace_config::require_tenant;

#[derive(Debug, Serialize)]
pub struct BranchSummary {
    pub branch_id:   String,
    pub branch_name: String,
    pub branch_code: String,
    pub region:      Option<String>,
    pub is_active:   bool,
    pub latitude:    Option<f64>,
    pub longitude:   Option<f64>,
}

fn branch_from_row(r: &sqlx::postgres::PgRow) -> BranchSummary {
    BranchSummary {
        branch_id:   r.try_get::<uuid::Uuid, _>("branch_id").map(|u| u.to_string()).unwrap_or_default(),
        branch_name: r.try_get("branch_name").unwrap_or_default(),
        branch_code: r.try_get("branch_code").unwrap_or_default(),
        region:      r.try_get::<Option<String>, _>("region").unwrap_or(None),
        is_active:   r.try_get("is_active").unwrap_or(true),
        latitude:    r.try_get::<Option<f64>, _>("latitude").unwrap_or(None),
        longitude:   r.try_get::<Option<f64>, _>("longitude").unwrap_or(None),
    }
}

pub async fn list_branches(
    State(state): State<AppState>,
    auth:         AuthUser,
) -> Result<Json<Vec<BranchSummary>>, AppError> {
    let tenant_id = require_tenant(&auth)?;

    let rows = sqlx::query(
        "SELECT branch_id, branch_name, branch_code, region, is_active, latitude, longitude \
         FROM branches WHERE tenant_id = $1 ORDER BY branch_name"
    )
    .bind(tenant_id)
    .fetch_all(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.iter().map(branch_from_row).collect()))
}

#[derive(Debug, Deserialize)]
pub struct CreateBranchRequest {
    pub branch_name: String,
    pub branch_code: String,
    pub region:      Option<String>,
    pub latitude:    Option<f64>,
    pub longitude:   Option<f64>,
}

pub async fn create_branch(
    State(state): State<AppState>,
    auth:         AuthUser,
    Json(req):    Json<CreateBranchRequest>,
) -> Result<Json<BranchSummary>, AppError> {
    let tenant_id = require_tenant(&auth)?;

    if req.branch_name.trim().is_empty() || req.branch_code.trim().is_empty() {
        return Err(AppError::Validation("branch_name and branch_code are required".to_string()));
    }

    let row = sqlx::query(
        "INSERT INTO branches (tenant_id, branch_name, branch_code, region, latitude, longitude) \
         VALUES ($1, $2, $3, $4, $5, $6) \
         RETURNING branch_id, branch_name, branch_code, region, is_active, latitude, longitude"
    )
    .bind(tenant_id)
    .bind(&req.branch_name)
    .bind(&req.branch_code)
    .bind(&req.region)
    .bind(req.latitude)
    .bind(req.longitude)
    .fetch_one(&state.pg)
    .await
    .map_err(|e| {
        if e.to_string().contains("branches_tenant_id_branch_code_key") {
            AppError::Validation(format!("Branch code '{}' already exists for this workspace", req.branch_code))
        } else {
            AppError::Internal(e.to_string())
        }
    })?;

    Ok(Json(branch_from_row(&row)))
}

#[derive(Debug, Deserialize)]
pub struct UpdateBranchRequest {
    pub branch_name: Option<String>,
    pub region:      Option<String>,
    pub is_active:   Option<bool>,
    pub latitude:    Option<f64>,
    pub longitude:   Option<f64>,
}

pub async fn update_branch(
    State(state):  State<AppState>,
    auth:          AuthUser,
    Path(branch_id): Path<String>,
    Json(req):     Json<UpdateBranchRequest>,
) -> Result<Json<BranchSummary>, AppError> {
    let tenant_id = require_tenant(&auth)?;

    let row = sqlx::query(
        "UPDATE branches SET \
            branch_name = COALESCE($3, branch_name), \
            region      = COALESCE($4, region), \
            is_active   = COALESCE($5, is_active), \
            latitude    = COALESCE($6, latitude), \
            longitude   = COALESCE($7, longitude) \
         WHERE branch_id = $1::uuid AND tenant_id = $2 \
         RETURNING branch_id, branch_name, branch_code, region, is_active, latitude, longitude"
    )
    .bind(&branch_id)
    .bind(tenant_id)
    .bind(&req.branch_name)
    .bind(&req.region)
    .bind(req.is_active)
    .bind(req.latitude)
    .bind(req.longitude)
    .fetch_optional(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::NotFound("Branch not found in this workspace".to_string()))?;

    Ok(Json(branch_from_row(&row)))
}

// ── PROXIMITY SEARCH (real gap #330) ─────────────────────────────
//
// Real gap closed: branches had no coordinates and no location-based
// query anywhere (confirmed by the audit report - "region on branches is
// an unindexed free-text label, not used in any query beyond exact
// match"). Haversine great-circle distance computed directly in SQL - no
// PostGIS dependency needed for a nearest-N query over what's realistically
// a few hundred branches per tenant at most.

#[derive(Debug, Deserialize)]
pub struct NearestBranchQuery {
    pub lat:   f64,
    pub lng:   f64,
    pub limit: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct NearestBranch {
    pub branch_id:     String,
    pub branch_name:   String,
    pub branch_code:   String,
    pub region:        Option<String>,
    pub latitude:      f64,
    pub longitude:     f64,
    pub distance_km:   f64,
}

pub async fn nearest_branches(
    State(state): State<AppState>,
    auth:         AuthUser,
    Query(q):     Query<NearestBranchQuery>,
) -> Result<Json<Vec<NearestBranch>>, AppError> {
    let tenant_id = require_tenant(&auth)?;
    let limit = q.limit.unwrap_or(5).clamp(1, 50);

    if !(-90.0..=90.0).contains(&q.lat) || !(-180.0..=180.0).contains(&q.lng) {
        return Err(AppError::Validation("lat must be in [-90,90] and lng in [-180,180]".to_string()));
    }

    // Haversine formula, real spherical-Earth great-circle distance
    // (radius 6371km) — not a flat Euclidean approximation, which
    // distorts meaningfully at the latitude ranges this platform's real
    // African/Kenyan branch network sits in.
    let rows = sqlx::query(
        "SELECT branch_id, branch_name, branch_code, region, latitude, longitude, \
                (6371 * acos(LEAST(1.0, GREATEST(-1.0, \
                    cos(radians($2)) * cos(radians(latitude)) * cos(radians(longitude) - radians($3)) \
                    + sin(radians($2)) * sin(radians(latitude)) \
                )))) AS distance_km \
         FROM branches \
         WHERE tenant_id = $1 AND is_active = TRUE AND latitude IS NOT NULL AND longitude IS NOT NULL \
         ORDER BY distance_km ASC LIMIT $4"
    )
    .bind(tenant_id)
    .bind(q.lat)
    .bind(q.lng)
    .bind(limit)
    .fetch_all(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| NearestBranch {
        branch_id:   r.try_get::<uuid::Uuid, _>("branch_id").map(|u| u.to_string()).unwrap_or_default(),
        branch_name: r.try_get("branch_name").unwrap_or_default(),
        branch_code: r.try_get("branch_code").unwrap_or_default(),
        region:      r.try_get::<Option<String>, _>("region").unwrap_or(None),
        latitude:    r.try_get("latitude").unwrap_or(0.0),
        longitude:   r.try_get("longitude").unwrap_or(0.0),
        distance_km: r.try_get("distance_km").unwrap_or(0.0),
    }).collect()))
}

// ── TELLER/BRANCH TILL RECONCILIATION (task #247) ────────────
// Real reconciliation over canonical_payments (the actual real-money
// table this codebase already aggregates for admin::payment_dashboard),
// branch-scoped via canonical_payments.branch_id (added by the same
// branches migration). Mirrors ledger_widgets.rs's record_shift_cashdrop
// pattern (expected computed from real posted data, not estimated) but
// at institutional/branch scale instead of a single-till business.

#[derive(Debug, Deserialize)]
pub struct TellerReconcileQuery {
    pub since: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Serialize)]
pub struct TellerReconcileResponse {
    pub branch_id:        String,
    pub expected_total:   f64,
    pub transaction_count: i64,
    pub since:             chrono::DateTime<chrono::Utc>,
}

pub async fn teller_branch_summary(
    State(state):  State<AppState>,
    auth:          AuthUser,
    Path(branch_id): Path<String>,
    Query(q):      Query<TellerReconcileQuery>,
) -> Result<Json<TellerReconcileResponse>, AppError> {
    let tenant_id = require_tenant(&auth)?;
    let since = q.since.unwrap_or_else(|| {
        chrono::Utc::now().date_naive().and_time(chrono::NaiveTime::MIN).and_utc()
    });

    let branch_exists = sqlx::query("SELECT 1 FROM branches WHERE branch_id = $1::uuid AND tenant_id = $2")
        .bind(&branch_id)
        .bind(tenant_id)
        .fetch_optional(&state.pg)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    if branch_exists.is_none() {
        return Err(AppError::NotFound("Branch not found in this workspace".to_string()));
    }

    let row = sqlx::query(
        "SELECT COALESCE(SUM(amount), 0)::float8 AS total, COUNT(*) AS n \
         FROM canonical_payments \
         WHERE tenant_id = $1 AND branch_id = $2::uuid AND created_at >= $3"
    )
    .bind(tenant_id)
    .bind(&branch_id)
    .bind(since)
    .fetch_one(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(TellerReconcileResponse {
        branch_id,
        expected_total:    row.try_get("total").unwrap_or(0.0),
        transaction_count: row.try_get("n").unwrap_or(0),
        since,
    }))
}
