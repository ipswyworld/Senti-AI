// core/api/src/compliance/case_management.rs
//
// Track 1 Phase 5.22: compliance case management.
//
// Confirmed greenfield before this — no case-management schema existed
// anywhere. Cases are opened two ways: manually via `create_case` (a
// compliance officer opening an investigation directly), and
// automatically — `create_case_internal` is called from
// compliance::watchlist::screen_user whenever a screen produces an
// auto_blocked/pending_review hit, and from compliance::onboarding
// whenever an onboarding assessment escalates to EDD. Both paths funnel
// through the same table/logic so there's one case lifecycle, not two.

use axum::extract::{State, Path, Query};
use axum::Json;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use crate::{AppState, error::AppError, auth::Claims};

#[derive(Debug, Serialize)]
pub struct ComplianceCase {
    pub case_id:               Uuid,
    pub tenant_id:             String,
    pub subject_ref:           String,
    pub case_type:             String,
    pub status:                String,
    pub source_ref:            Option<String>,
    pub assigned_investigator: Option<String>,
    pub opened_at:             DateTime<Utc>,
    pub closed_at:             Option<DateTime<Utc>>,
    pub resolution:            Option<String>,
    /// Optimistic-lock version (A-24): send it back as `expected_version` when assigning or closing.
    pub version:               i64,
}

#[derive(Debug, Serialize)]
pub struct CaseNote {
    pub note_id:    Uuid,
    pub case_id:    Uuid,
    pub author:     String,
    pub note:       String,
    pub created_at: DateTime<Utc>,
}

/// Shared by both the manual `create_case` handler and every automatic
/// trigger (watchlist hits, EDD escalation) — one insert path, not one
/// per caller.
pub async fn create_case_internal(
    pg:          &sqlx::PgPool,
    tenant_id:   &str,
    subject_ref: &str,
    case_type:   &str,
    source_ref:  Option<&str>,
) -> Result<Uuid, sqlx::Error> {
    let case_id = Uuid::new_v4();
    sqlx::query!(
        r#"INSERT INTO compliance_cases (case_id, tenant_id, subject_ref, case_type, source_ref)
           VALUES ($1, $2, $3, $4, $5)"#,
        case_id, tenant_id, subject_ref, case_type, source_ref,
    )
    .execute(pg)
    .await?;
    Ok(case_id)
}

#[derive(Debug, Deserialize)]
pub struct CreateCasePayload {
    pub subject_ref: String,
    pub case_type:   String, // aml|kyc_review|fraud|onboarding_edd
}

pub async fn create_case(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<CreateCasePayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_key();

    let case_id = create_case_internal(&state.pg, &tenant_id, &payload.subject_ref, &payload.case_type, None)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({ "case_id": case_id, "status": "open" })))
}

pub async fn list_cases(
    State(state): State<AppState>,
    claims: Claims,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> Result<Json<Vec<ComplianceCase>>, AppError> {
    let tenant_id = claims.tenant_key();
    let status = params.get("status").map(|s| s.as_str()).unwrap_or("open");

    let rows = sqlx::query_as!(ComplianceCase,
        r#"SELECT case_id, tenant_id, subject_ref, case_type, status, source_ref,
                  assigned_investigator, opened_at, closed_at, resolution, version
           FROM compliance_cases
           WHERE tenant_id = $1 AND status = $2
           ORDER BY opened_at DESC LIMIT 200"#,
        tenant_id, status,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(rows))
}

#[derive(Debug, Deserialize)]
pub struct AssignCasePayload {
    pub investigator: String,
    /// A-24: the case `version` this was based on; a changed case gives 409 instead of being overwritten.
    #[serde(default)]
    pub expected_version: Option<i64>,
}

/// 404 unless the case belongs to this workspace, so a list for someone else's case is not an empty success.
pub(crate) async fn require_own_case(state: &AppState, tenant_id: &str, case_id: Uuid) -> Result<(), AppError> {
    sqlx::query_scalar::<_, Uuid>("SELECT case_id FROM compliance_cases WHERE case_id = $1 AND tenant_id = $2")
        .bind(case_id).bind(tenant_id)
        .fetch_optional(&state.pg).await
        .map_err(|e| AppError::Internal(e.to_string()))?
        .map(|_| ())
        .ok_or_else(|| AppError::NotFound("Case not found in this workspace".to_string()))
}

/// Why an assign/close changed no row: missing (404), already closed (409) or edited meanwhile (409).
async fn case_unchanged_reason(state: &AppState, case_id: Uuid, tenant_id: &str, action: &str) -> AppError {
    let status: Option<String> = sqlx::query_scalar("SELECT status FROM compliance_cases WHERE case_id = $1 AND tenant_id = $2")
        .bind(case_id).bind(tenant_id)
        .fetch_optional(&state.pg).await.ok().flatten();
    match status.as_deref() {
        None => AppError::NotFound("Case not found in this workspace".to_string()),
        Some("closed") => AppError::Conflict(format!("Case is closed; it cannot be {action}")),
        Some(_) => AppError::Conflict("This case changed since you loaded it. Reload and try again.".to_string()),
    }
}

/// SECURITY FIX (real IDOR, found by audit): this UPDATE had no
/// tenant_id filter at all - any authenticated user of any tenant could
/// reassign another tenant's AML/fraud investigation to an arbitrary
/// investigator just by guessing/enumerating case_id.
pub async fn assign_case(
    State(state): State<AppState>,
    claims: Claims,
    Path(case_id): Path<Uuid>,
    Json(payload): Json<AssignCasePayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_key();
    // State guard: a closed case is not reopened by assigning it (it used to flip straight back to 'investigating').
    let result = sqlx::query(
        "UPDATE compliance_cases SET assigned_investigator = $1, status = 'investigating', version = COALESCE($4, version)          WHERE case_id = $2 AND tenant_id = $3 AND status IN ('open', 'investigating', 'escalated')",
    )
    .bind(&payload.investigator).bind(case_id).bind(&tenant_id).bind(payload.expected_version)
    .execute(&state.pg)
    .await
    .map_err(AppError::from_write)?;

    if result.rows_affected() == 0 {
        return Err(case_unchanged_reason(&state, case_id, &tenant_id, "reassigned").await);
    }
    Ok(Json(serde_json::json!({ "case_id": case_id, "status": "investigating", "assigned_investigator": payload.investigator })))
}

#[derive(Debug, Deserialize)]
pub struct AddCaseNotePayload {
    pub note: String,
}

/// SECURITY FIX (real IDOR, found by audit): inserted a note under any
/// case_id with no verification the case belongs to the caller's own
/// tenant - real fix confirms ownership via compliance_cases before
/// writing.
pub async fn add_case_note(
    State(state): State<AppState>,
    claims: Claims,
    Path(case_id): Path<Uuid>,
    Json(payload): Json<AddCaseNotePayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_key();
    let author = claims.sub.clone();
    let note_id = Uuid::new_v4();

    let case_exists: Option<Uuid> = sqlx::query_scalar!(
        "SELECT case_id FROM compliance_cases WHERE case_id = $1 AND tenant_id = $2",
        case_id, tenant_id,
    )
    .fetch_optional(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;
    if case_exists.is_none() {
        return Err(AppError::NotFound("Case not found in this workspace".to_string()));
    }

    sqlx::query!(
        r#"INSERT INTO case_notes (note_id, case_id, tenant_id, author, note)
           VALUES ($1, $2, $3, $4, $5)"#,
        note_id, case_id, tenant_id, author, payload.note,
    )
    .execute(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({ "note_id": note_id, "case_id": case_id })))
}

/// SECURITY FIX (real IDOR, found by audit): read another tenant's
/// investigation notes for any case_id, no tenant check at all -
/// case_notes.tenant_id was already stored (add_case_note inserts it)
/// but never checked here.
pub async fn list_case_notes(
    State(state): State<AppState>,
    claims: Claims,
    Path(case_id): Path<Uuid>,
) -> Result<Json<Vec<CaseNote>>, AppError> {
    let tenant_id = claims.tenant_key();
    require_own_case(&state, &tenant_id, case_id).await?;
    let rows = sqlx::query_as!(CaseNote,
        r#"SELECT note_id, case_id, author, note, created_at
           FROM case_notes WHERE case_id = $1 AND tenant_id = $2 ORDER BY created_at ASC"#,
        case_id, tenant_id,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(rows))
}

#[derive(Debug, Deserialize)]
pub struct CloseCasePayload {
    pub resolution: String,
    /// A-24: the case `version` this was based on.
    #[serde(default)]
    pub expected_version: Option<i64>,
}

/// SECURITY FIX (real IDOR, found by audit): no tenant_id filter - any
/// authenticated user of any tenant could close another tenant's open
/// AML/fraud investigation with an arbitrary resolution text.
pub async fn close_case(
    State(state): State<AppState>,
    claims: Claims,
    Path(case_id): Path<Uuid>,
    Json(payload): Json<CloseCasePayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_key();
    // State guard: closing twice used to overwrite the first resolution and closing time (the audit record).
    let result = sqlx::query(
        "UPDATE compliance_cases SET status = 'closed', closed_at = NOW(), resolution = $1, version = COALESCE($4, version)          WHERE case_id = $2 AND tenant_id = $3 AND status <> 'closed'",
    )
    .bind(&payload.resolution).bind(case_id).bind(&tenant_id).bind(payload.expected_version)
    .execute(&state.pg)
    .await
    .map_err(AppError::from_write)?;

    if result.rows_affected() == 0 {
        return Err(case_unchanged_reason(&state, case_id, &tenant_id, "closed again").await);
    }
    Ok(Json(serde_json::json!({ "case_id": case_id, "status": "closed" })))
}
