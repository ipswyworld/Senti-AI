// core/api/src/collaboration.rs
//
// Track 2 Wave 5: AI-native Collaboration — presence/locking first slice.
// Confirmed no CRDT/OT/shared-editing infrastructure exists anywhere in
// this codebase — full real-time multi-party co-editing needs a
// WebSocket-driven CRDT sync layer this pass can't build and verify
// end-to-end (no live environment to test concurrent edits against).
// This is the honest, buildable slice: who's viewing/editing a given
// artifact (a Response Composer output, a workflow instance, a goal)
// right now, with a soft edit-lock — collaboration *awareness*, not yet
// collaborative *editing*. `useAdminWebSocket`'s existing hub already
// broadcasts events (Track 0-era); presence updates ride the same
// mechanism rather than a new transport.

use axum::extract::{State, Path};
use axum::Json;
use serde::Deserialize;
use crate::{AppState, error::AppError, auth::Claims};

#[derive(Debug, Deserialize)]
pub struct UpdatePresencePayload {
    pub mode: String, // viewing|editing
}

pub async fn update_presence(
    State(state): State<AppState>,
    claims: Claims,
    Path(artifact_ref): Path<String>,
    Json(payload): Json<UpdatePresencePayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let user_hash = claims.sub.clone();

    // An editing lock is soft/advisory (this is presence tracking, not a
    // hard mutex) — the point is showing "someone else is editing this,"
    // not preventing a second edit outright.
    sqlx::query!(
        r#"INSERT INTO artifact_presence (tenant_id, artifact_ref, user_hash, mode, last_seen_at)
           VALUES ($1, $2, $3, $4, NOW())
           ON CONFLICT (tenant_id, artifact_ref, user_hash) DO UPDATE SET
               mode = EXCLUDED.mode, last_seen_at = NOW()"#,
        tenant_id, artifact_ref, user_hash, payload.mode,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({ "artifact_ref": artifact_ref, "mode": payload.mode })))
}

/// Everyone actively present on an artifact in the last 2 minutes — a
/// presence row older than that is treated as stale (the user closed the
/// tab/lost connection without an explicit leave signal) rather than
/// requiring a separate cleanup job for this first slice.
pub async fn get_presence(
    State(state): State<AppState>,
    claims: Claims,
    Path(artifact_ref): Path<String>,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());

    let rows = sqlx::query!(
        r#"SELECT user_hash, mode, last_seen_at FROM artifact_presence
           WHERE tenant_id = $1 AND artifact_ref = $2 AND last_seen_at > NOW() - INTERVAL '2 minutes'"#,
        tenant_id, artifact_ref,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| serde_json::json!({
        "user_hash": r.user_hash, "mode": r.mode, "last_seen_at": r.last_seen_at,
    })).collect()))
}

#[derive(Debug, Deserialize)]
pub struct AddEditLogEntryPayload {
    pub entry_type:    String, // comment|suggestion|change|approval_request
    pub content:       String,
    pub target_field:  Option<String>,
}

/// Append-only edit/comment log — "who changed/commented what," a
/// durable record beyond presence's ephemeral "who's looking right now."
/// A conflicting concurrent edit isn't prevented (that needs real CRDT/OT
/// sync), but it IS detectable: two unresolved `change` entries against
/// the same target_field are a visible conflict a caller can surface.
pub async fn add_edit_log_entry(
    State(state): State<AppState>,
    claims: Claims,
    Path(artifact_ref): Path<String>,
    Json(payload): Json<AddEditLogEntryPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let user_hash = claims.sub.clone();
    let entry_id = uuid::Uuid::new_v4();

    sqlx::query!(
        r#"INSERT INTO artifact_edit_log (entry_id, tenant_id, artifact_ref, user_hash, entry_type, content, target_field)
           VALUES ($1, $2, $3, $4, $5, $6, $7)"#,
        entry_id, tenant_id, artifact_ref, user_hash, payload.entry_type, payload.content, payload.target_field,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({ "entry_id": entry_id, "status": "recorded" })))
}

pub async fn list_edit_log(
    State(state): State<AppState>,
    claims: Claims,
    Path(artifact_ref): Path<String>,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());

    let rows = sqlx::query!(
        r#"SELECT entry_id, user_hash, entry_type, content, target_field, resolved, resolved_by, created_at
           FROM artifact_edit_log WHERE tenant_id = $1 AND artifact_ref = $2 ORDER BY created_at ASC"#,
        tenant_id, artifact_ref,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| serde_json::json!({
        "entry_id": r.entry_id, "user_hash": r.user_hash, "entry_type": r.entry_type,
        "content": r.content, "target_field": r.target_field, "resolved": r.resolved,
        "resolved_by": r.resolved_by, "created_at": r.created_at,
    })).collect()))
}

/// Surfaces unresolved `change` entries that share the same target_field
/// — the detectable-conflict signal this append-only log can offer
/// without real operational transform: two people changed the same field
/// and neither has been marked resolved yet.
pub async fn detect_conflicts(
    State(state): State<AppState>,
    claims: Claims,
    Path(artifact_ref): Path<String>,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());

    let rows = sqlx::query!(
        r#"SELECT target_field, COUNT(*) as "conflicting_entries!", array_agg(DISTINCT user_hash) as "users!"
           FROM artifact_edit_log
           WHERE tenant_id = $1 AND artifact_ref = $2 AND entry_type = 'change'
             AND resolved = FALSE AND target_field IS NOT NULL
           GROUP BY target_field
           HAVING COUNT(*) > 1"#,
        tenant_id, artifact_ref,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| serde_json::json!({
        "target_field": r.target_field, "conflicting_entries": r.conflicting_entries, "users": r.users,
    })).collect()))
}

pub async fn resolve_edit_log_entry(
    State(state): State<AppState>,
    claims: Claims,
    Path(entry_id): Path<uuid::Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let resolver = claims.sub.clone();
    sqlx::query!(
        "UPDATE artifact_edit_log SET resolved = TRUE, resolved_by = $1, resolved_at = NOW() WHERE entry_id = $2",
        resolver, entry_id,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({ "entry_id": entry_id, "status": "resolved" })))
}
