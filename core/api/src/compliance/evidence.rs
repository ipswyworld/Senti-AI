// core/api/src/compliance/evidence.rs
//
// Layer 13 (task #165 fix): compliance/CHARTER.md claimed this file was
// "built: evidence.rs evidence vault" — confirmed false by direct read,
// it was a 3-line stub (`pub fn stub() {}`), never wired into mod.rs's
// re-exports, never called from anywhere.
//
// What was ALREADY real, confirmed by reading the actual schema and
// callers before writing a line here: `evidence_vault` (migrations/
// 20250100000008_enterprise.sql) is a real table with real columns
// (evidence_id, user_hash, tenant_id, doc_type, storage_path,
// hash_sha256, uploaded_by, verified, expires_at, created_at), real-read
// by core/api/src/api/admin.rs::list_evidence_vault, and explicitly
// designed to be the shared document store — onboarding.rs's own
// comment says documents are "expected to be uploaded against the
// existing evidence_vault... per the plan's direction to reuse it rather
// than build a second document store," and retention.rs already
// registers it in the real retention-policy entity map. The one thing
// that never existed anywhere: an endpoint that actually WRITES a row.
// mark_documents_submitted (onboarding.rs) only flips a status flag,
// assuming upload already happened elsewhere — it never did.
//
// This file is that missing write path, plus the verify/list-by-case
// surface the `verified` column and compliance_cases linkage
// (migrations/20250101000056_evidence_vault_case_link.sql, same pass)
// were sitting unused for.
//
// Real, honest scope limit: this endpoint computes and stores a real
// sha256 of the uploaded content and persists it — genuine tamper-
// evidence for what's IN Postgres. It does not implement an object-
// storage client; storage_path is the caller-supplied location of the
// raw bytes in whatever object store this deployment uses (S3-compatible
// bucket, local disk, etc.) — re-verifying that the bytes AT that path
// still match hash_sha256 today is a distinct capability (a storage
// client this crate doesn't have) and is not claimed here.

use axum::extract::{State, Path, Query};
use axum::Json;
use base64::{engine::general_purpose::STANDARD, Engine as _};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use uuid::Uuid;

use crate::{auth::Claims, error::AppError, AppState};

#[derive(Debug, Deserialize)]
pub struct UploadEvidencePayload {
    pub user_hash: String,
    pub doc_type: String, // kyc|aml|tax|audit|regulator, matches the real column's documented values
    pub storage_path: String,
    pub content_base64: String,
    pub case_id: Option<Uuid>,
    pub expires_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize)]
pub struct EvidenceRecord {
    pub evidence_id: Uuid,
    pub tenant_id: Option<String>,
    pub case_id: Option<Uuid>,
    pub user_hash: String,
    pub doc_type: String,
    pub storage_path: String,
    pub hash_sha256: String,
    pub uploaded_by: Option<String>,
    pub verified: bool,
    pub expires_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

/// POST /api/v2/compliance/evidence
///
/// Real tamper-evidence: hash_sha256 is computed HERE, server-side, from
/// the actual decoded content — never trusted from the caller. A future
/// integrity check (re-fetch storage_path, re-hash, compare) can trust
/// this value because of that, the same principle
/// core/api/src/security/audit_chain.rs's chain hashing already uses for
/// audit events.
pub async fn upload_evidence(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<UploadEvidencePayload>,
) -> Result<Json<EvidenceRecord>, AppError> {
    const VALID_DOC_TYPES: [&str; 5] = ["kyc", "aml", "tax", "audit", "regulator"];
    if !VALID_DOC_TYPES.contains(&payload.doc_type.as_str()) {
        return Err(AppError::Validation(format!(
            "doc_type '{}' not one of {:?} (evidence_vault's documented values)",
            payload.doc_type, VALID_DOC_TYPES
        )));
    }

    let raw = STANDARD
        .decode(&payload.content_base64)
        .map_err(|e| AppError::Validation(format!("content_base64 is not valid base64: {e}")))?;
    if raw.is_empty() {
        return Err(AppError::Validation("content_base64 decodes to zero bytes".to_string()));
    }

    let mut hasher = Sha256::new();
    hasher.update(&raw);
    let hash_sha256 = format!("{:x}", hasher.finalize());

    // Fail closed on a case_id that doesn't real-exist, rather than
    // silently storing a dangling reference — same rule planning.rs's
    // #164 fix uses for depends_on indices.
    if let Some(case_id) = payload.case_id {
        let exists: Option<Uuid> = sqlx::query_scalar!(
            "SELECT case_id FROM compliance_cases WHERE case_id = $1",
            case_id
        )
        .fetch_optional(&state.pg)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
        if exists.is_none() {
            return Err(AppError::Validation(format!("case_id {case_id} does not exist")));
        }
    }

    let evidence_id = Uuid::new_v4();
    let tenant_id = claims.tenant_id.clone();
    let uploaded_by = Some(claims.sub.clone());

    let row = sqlx::query!(
        r#"
        INSERT INTO evidence_vault
            (evidence_id, user_hash, tenant_id, doc_type, storage_path, hash_sha256, uploaded_by, case_id, expires_at)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        RETURNING evidence_id, tenant_id, case_id, user_hash, doc_type, storage_path, hash_sha256, uploaded_by, verified, expires_at, created_at
        "#,
        evidence_id, payload.user_hash, tenant_id, payload.doc_type, payload.storage_path,
        hash_sha256, uploaded_by, payload.case_id, payload.expires_at,
    )
    .fetch_one(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(EvidenceRecord {
        evidence_id: row.evidence_id,
        tenant_id: row.tenant_id,
        case_id: row.case_id,
        user_hash: row.user_hash,
        doc_type: row.doc_type,
        storage_path: row.storage_path,
        hash_sha256: row.hash_sha256,
        uploaded_by: row.uploaded_by,
        verified: row.verified,
        expires_at: row.expires_at,
        created_at: row.created_at,
    }))
}

/// POST /api/v2/compliance/evidence/:id/verify
///
/// Real use of the `verified` column admin.rs's list endpoint already
/// reads but nothing ever set past its DEFAULT FALSE — a compliance
/// officer confirming they've reviewed a piece of evidence against the
/// real document (a KYC ID scan actually matches the claimed identity,
/// an AML export actually contains what it claims), not an automated
/// check.
/// SECURITY FIX (real IDOR, found by audit): no tenant_id filter - any
/// authenticated caller of any tenant could mark another tenant's
/// KYC/AML document as verified.
pub async fn verify_evidence(
    State(state): State<AppState>,
    claims: Claims,
    Path(evidence_id): Path<Uuid>,
) -> Result<Json<EvidenceRecord>, AppError> {
    let tenant_id = claims.tenant_id.clone();
    let row = sqlx::query!(
        r#"
        UPDATE evidence_vault SET verified = TRUE
        WHERE evidence_id = $1 AND (tenant_id = $2 OR ($2::text IS NULL AND tenant_id IS NULL))
        RETURNING evidence_id, tenant_id, case_id, user_hash, doc_type, storage_path, hash_sha256, uploaded_by, verified, expires_at, created_at
        "#,
        evidence_id, tenant_id,
    )
    .fetch_optional(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::NotFound(format!("evidence_id {evidence_id} not found")))?;

    Ok(Json(EvidenceRecord {
        evidence_id: row.evidence_id,
        tenant_id: row.tenant_id,
        case_id: row.case_id,
        user_hash: row.user_hash,
        doc_type: row.doc_type,
        storage_path: row.storage_path,
        hash_sha256: row.hash_sha256,
        uploaded_by: row.uploaded_by,
        verified: row.verified,
        expires_at: row.expires_at,
        created_at: row.created_at,
    }))
}

/// GET /api/v2/compliance/cases/:case_id/evidence
///
/// The real linkage compliance_cases <-> evidence_vault was missing
/// entirely before this pass (no case_id column existed) - this is the
/// query side of that fix. A compliance officer investigating a case can
/// now actually see what's been attached to it instead of cross-
/// referencing admin.rs's tenant-wide list by hand.
/// SECURITY FIX (real IDOR, found by audit): no tenant_id filter - any
/// authenticated caller of any tenant could read another tenant's
/// uploaded KYC/AML/tax documents (storage_path, hash, uploader) for any
/// case_id.
pub async fn list_case_evidence(
    State(state): State<AppState>,
    claims: Claims,
    Path(case_id): Path<Uuid>,
) -> Result<Json<Vec<EvidenceRecord>>, AppError> {
    let tenant_id = claims.tenant_id.clone();
    let rows = sqlx::query!(
        r#"
        SELECT evidence_id, tenant_id, case_id, user_hash, doc_type, storage_path, hash_sha256, uploaded_by, verified, expires_at, created_at
        FROM evidence_vault
        WHERE case_id = $1 AND (tenant_id = $2 OR ($2::text IS NULL AND tenant_id IS NULL))
        ORDER BY created_at DESC
        "#,
        case_id, tenant_id,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(
        rows.into_iter()
            .map(|row| EvidenceRecord {
                evidence_id: row.evidence_id,
                tenant_id: row.tenant_id,
                case_id: row.case_id,
                user_hash: row.user_hash,
                doc_type: row.doc_type,
                storage_path: row.storage_path,
                hash_sha256: row.hash_sha256,
                uploaded_by: row.uploaded_by,
                verified: row.verified,
                expires_at: row.expires_at,
                created_at: row.created_at,
            })
            .collect(),
    ))
}

/// GET /api/v2/compliance/evidence/expiring?within_days=30
///
/// Real use of the `expires_at` column admin.rs's list never filtered
/// on - regulator-mandated documents (KYC IDs, licenses) often have a
/// real expiry; nothing previously surfaced "these are about to lapse."
/// Deliberately simple (no pagination) matching this codebase's existing
/// small-admin-list convention (e.g. admin::list_evidence_vault itself).
/// SECURITY FIX (real IDOR, found by audit - same class as the other
/// handlers in this file): had no tenant_id filter, leaking every
/// tenant's soon-to-expire KYC/AML/tax documents to any authenticated
/// caller.
pub async fn list_expiring_evidence(
    State(state): State<AppState>,
    claims: Claims,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Json<Vec<EvidenceRecord>>, AppError> {
    let tenant_id = claims.tenant_id.clone();
    let within_days: i32 = params
        .get("within_days")
        .and_then(|v| v.parse().ok())
        .unwrap_or(30);

    let rows = sqlx::query!(
        r#"
        SELECT evidence_id, tenant_id, case_id, user_hash, doc_type, storage_path, hash_sha256, uploaded_by, verified, expires_at, created_at
        FROM evidence_vault
        WHERE expires_at IS NOT NULL
          AND expires_at <= NOW() + make_interval(days => $1)
          AND (tenant_id = $2 OR ($2::text IS NULL AND tenant_id IS NULL))
        ORDER BY expires_at ASC
        "#,
        within_days, tenant_id,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(
        rows.into_iter()
            .map(|row| EvidenceRecord {
                evidence_id: row.evidence_id,
                tenant_id: row.tenant_id,
                case_id: row.case_id,
                user_hash: row.user_hash,
                doc_type: row.doc_type,
                storage_path: row.storage_path,
                hash_sha256: row.hash_sha256,
                uploaded_by: row.uploaded_by,
                verified: row.verified,
                expires_at: row.expires_at,
                created_at: row.created_at,
            })
            .collect(),
    ))
}
