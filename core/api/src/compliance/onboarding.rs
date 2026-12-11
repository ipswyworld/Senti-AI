// core/api/src/compliance/onboarding.rs
//
// Track 1 Phase 5.21: CDD/EDD customer onboarding workflow.
//
// Confirmed greenfield before this — no onboarding schema, no risk-tiering
// logic existed anywhere. Standard CDD by default; auto-escalates to EDD
// (`escalated_edd` status + an auto-opened `onboarding_edd` compliance
// case) on any of: a PEP/sanctions watchlist hit, declared monthly
// transaction volume over a configurable threshold, or a legal-entity
// customer (higher default scrutiny than an individual). This is a
// general CBK/SASRA-aligned design, not an implementation of one specific
// regulator's published circular — no such document was supplied to build
// against, and the thresholds below are conservative defaults meant to be
// tuned once real regulatory/compliance guidance is available.

use axum::extract::{State, Path};
use axum::Json;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use crate::{AppState, error::AppError, auth::Claims};
use crate::compliance::case_management::create_case_internal;

/// Declared monthly volume above this (KES) triggers EDD regardless of
/// other factors. Deliberately conservative and easy to find/tune later —
/// not sourced from a specific regulatory threshold.
const EDD_VOLUME_THRESHOLD_KES: f64 = 1_000_000.0;

#[derive(Debug, Serialize)]
pub struct CustomerOnboarding {
    pub onboarding_id:           Uuid,
    pub tenant_id:               String,
    pub customer_ref:            String,
    pub full_name:               String,
    pub customer_type:           String,
    pub declared_monthly_volume: Option<f64>,
    pub status:                  String,
    pub risk_tier:               Option<String>,
    pub initiated_by:            Option<String>,
    pub created_at:              DateTime<Utc>,
    pub completed_at:            Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct StartOnboardingPayload {
    pub customer_ref:            String,
    pub full_name:                String,
    pub customer_type:            Option<String>, // individual|legal_entity, default individual
    pub declared_monthly_volume:  Option<f64>,
}

pub async fn start_onboarding(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<StartOnboardingPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let initiated_by = claims.sub.clone();
    let onboarding_id = Uuid::new_v4();
    let customer_type = payload.customer_type.unwrap_or_else(|| "individual".to_string());

    sqlx::query!(
        r#"INSERT INTO customer_onboarding
               (onboarding_id, tenant_id, customer_ref, full_name, customer_type,
                declared_monthly_volume, initiated_by)
           VALUES ($1, $2, $3, $4, $5, $6::FLOAT8, $7)"#,
        onboarding_id, tenant_id, payload.customer_ref, payload.full_name, customer_type,
        payload.declared_monthly_volume, initiated_by,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({
        "onboarding_id": onboarding_id,
        "status": "pending_documents"
    })))
}

/// Documents are expected to be uploaded against the existing
/// `evidence_vault` (per the plan's direction to reuse it rather than
/// build a second document store), keyed by `customer_ref` as
/// `evidence_vault.user_hash`. This just flips the onboarding status once
/// the caller confirms documents are in — it does not re-implement
/// upload/storage itself.
pub async fn mark_documents_submitted(
    State(state): State<AppState>,
    claims: Claims,
    Path(onboarding_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    // A-60: scoped to the caller's workspace; this used to advance ANY onboarding to review given its id.
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let done = sqlx::query(
        "UPDATE customer_onboarding SET status = 'under_review' \
         WHERE onboarding_id = $1 AND tenant_id = $2 AND status = 'pending_documents'",
    )
    .bind(onboarding_id).bind(&tenant_id)
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    if done.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("onboarding {onboarding_id} not found or not awaiting documents")));
    }

    Ok(Json(serde_json::json!({ "onboarding_id": onboarding_id, "status": "under_review" })))
}

/// The core risk-tiering step: screens the customer, folds in volume and
/// entity-type factors, computes a risk score/tier, records the
/// assessment, and — if the result is `enhanced` — escalates the
/// onboarding and auto-opens an `onboarding_edd` compliance case in the
/// same transaction-adjacent flow (not a separate manual step an officer
/// might forget to do).
pub async fn assess_risk(
    State(state): State<AppState>,
    claims: Claims,
    Path(onboarding_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());

    let onboarding = sqlx::query!(
        r#"SELECT customer_ref, full_name, customer_type,
                  declared_monthly_volume::FLOAT8 as declared_monthly_volume
           FROM customer_onboarding WHERE onboarding_id = $1 AND tenant_id = $2"#,
        onboarding_id, tenant_id,
    )
    .fetch_optional(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::NotFound(format!("Onboarding {} not found", onboarding_id)))?;

    // 1. AML/PEP/sanctions screen — reuses the one existing screening
    // implementation (senti_core::compliance::screen_user via the
    // watchlist wrapper), not a second parallel screen.
    let hit = crate::compliance::watchlist::screen_user(
        &onboarding.customer_ref, &onboarding.full_name, Some(&tenant_id), &state.pg,
    ).await?;

    let watchlist_hit = hit.is_some();
    let watchlist_status = hit.as_ref().map(|h| h.status.clone());
    let is_legal_entity = onboarding.customer_type == "legal_entity";
    let declared_volume: f64 = onboarding.declared_monthly_volume.unwrap_or(0.0);
    let volume_over_threshold = declared_volume > EDD_VOLUME_THRESHOLD_KES;

    // 2. Score: any one EDD trigger is sufficient on its own (matches the
    // plan's "escalate on ANY of..." framing) — the numeric score exists
    // to record magnitude for the assessment record, not to average away
    // a single serious trigger.
    let mut score: f64 = 0.0;
    if let Some(status) = &watchlist_status {
        score += if status == "auto_blocked" { 0.9 } else { 0.5 }; // pending_review
    }
    if is_legal_entity {
        score += 0.3;
    }
    if volume_over_threshold {
        score += 0.3;
    }
    let score = score.min(1.0);

    let tier = if watchlist_hit || is_legal_entity || volume_over_threshold { "enhanced" } else { "standard" };

    let risk_factors = serde_json::json!({
        "watchlist_hit": watchlist_hit,
        "watchlist_status": watchlist_status,
        "customer_type": onboarding.customer_type,
        "declared_monthly_volume": declared_volume,
        "volume_over_threshold": volume_over_threshold,
        "volume_threshold_kes": EDD_VOLUME_THRESHOLD_KES,
    });

    // P0-8: the assessment row and the status change commit together, and the status only moves from a state that
    // is still waiting for an assessment. Without the guard a second call re-assessed a customer who was already
    // approved, rejected or escalated to EDD and put them back to 'under_review' (undoing a decision, or downgrading
    // an EDD escalation). Re-assessing while still under review stays allowed; the row lock orders such calls.
    let new_status = if tier == "enhanced" { "escalated_edd" } else { "under_review" };
    let mut tx = state.pg.begin().await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    let moved = sqlx::query!(
        r#"UPDATE customer_onboarding SET risk_tier = $1, status = $2
           WHERE onboarding_id = $3 AND tenant_id = $4 AND status IN ('pending_documents', 'under_review')"#,
        tier, new_status, onboarding_id, tenant_id,
    )
    .execute(&mut *tx)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    if moved.rows_affected() == 0 {
        return Err(AppError::Conflict(
            "Onboarding is already escalated or decided, or is being assessed by another request".to_string(),
        ));
    }
    sqlx::query!(
        r#"INSERT INTO cdd_edd_assessments (onboarding_id, tenant_id, risk_factors, risk_score, tier, assessed_by)
           VALUES ($1, $2, $3, $4::float8, $5, 'system')"#,
        onboarding_id, tenant_id, risk_factors, score, tier,
    )
    .execute(&mut *tx)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    tx.commit().await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    let mut case_id = None;
    if tier == "enhanced" {
        let id = create_case_internal(
            &state.pg, &tenant_id, &onboarding.customer_ref, "onboarding_edd",
            Some(&onboarding_id.to_string()),
        )
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
        case_id = Some(id);
    }

    Ok(Json(serde_json::json!({
        "onboarding_id": onboarding_id,
        "risk_tier": tier,
        "risk_score": score,
        "status": new_status,
        "case_id": case_id,
    })))
}

pub async fn get_onboarding(
    State(state): State<AppState>,
    claims: Claims,
    Path(onboarding_id): Path<Uuid>,
) -> Result<Json<CustomerOnboarding>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());

    let row = sqlx::query_as!(CustomerOnboarding,
        r#"SELECT onboarding_id, tenant_id, customer_ref, full_name, customer_type,
                  declared_monthly_volume::FLOAT8 as declared_monthly_volume,
                  status, risk_tier, initiated_by, created_at, completed_at
           FROM customer_onboarding WHERE onboarding_id = $1 AND tenant_id = $2"#,
        onboarding_id, tenant_id,
    )
    .fetch_optional(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::NotFound(format!("Onboarding {} not found", onboarding_id)))?;

    Ok(Json(row))
}

#[derive(Debug, Deserialize)]
pub struct DecideOnboardingPayload {
    pub approved: bool,
    pub reason:   Option<String>,
}

pub async fn decide_onboarding(
    State(state): State<AppState>,
    _claims: Claims,
    Path(onboarding_id): Path<Uuid>,
    Json(payload): Json<DecideOnboardingPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let new_status = if payload.approved { "approved" } else { "rejected" };
    // A decision is only valid from a state that is awaiting one (see the status list in migration 24). With no
    // guard a KYC could be approved while still pending_documents (skipping review), or an approved customer
    // flipped to rejected, or the reverse, by a second call.
    let decided = sqlx::query!(
        r#"UPDATE customer_onboarding SET status = $1, completed_at = NOW()
           WHERE onboarding_id = $2 AND status IN ('under_review', 'escalated_edd')"#,
        new_status, onboarding_id,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    if decided.rows_affected() == 0 {
        return Err(AppError::Conflict(
            "Onboarding not found, not yet under review, or already decided".to_string(),
        ));
    }

    Ok(Json(serde_json::json!({ "onboarding_id": onboarding_id, "status": new_status, "reason": payload.reason })))
}
