// core/api/src/api/handlers/ledger.rs
// Ledger route handlers

use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use crate::AppState;
use crate::error::AppError;
use crate::auth::service_account::ServiceAccount;
use senti_core::ledger::{self, JournalEntryRequest};
use uuid::Uuid;

// Real gap closed: this handler previously had NO authentication at all
// (no Claims, no API key, nothing) - any caller reaching the route
// (network-boundary protection only) could post arbitrary GL journal
// entries. `ServiceAccount` (required, not optional) now gates this the
// same way every other write path in this codebase is gated by a real
// credential check.
pub async fn post_journal(
    State(state): State<AppState>,
    service_account: ServiceAccount,
    Json(payload): Json<JournalEntryRequest>,
) -> Result<impl IntoResponse, AppError> {
    tracing::info!(service_account = %service_account.name, "post_journal called");
    let journal_id = ledger::post_journal_entry(&state.pg, payload).await
        .map_err(AppError::Validation)?;

    Ok((StatusCode::OK, Json(serde_json::json!({ "journal_id": journal_id.to_string() }))))
}

#[derive(serde::Deserialize)]
pub struct ReversalRequest {
    pub journal_id: String,
    pub reason:     String,
    pub created_by: Option<String>,
}

pub async fn reverse_journal(
    State(state): State<AppState>,
    service_account: ServiceAccount,
    Json(payload): Json<ReversalRequest>,
) -> Result<impl IntoResponse, AppError> {
    tracing::info!(service_account = %service_account.name, "reverse_journal called");
    let original_id = Uuid::parse_str(&payload.journal_id)
        .map_err(|_| AppError::Validation("Invalid journal_id format".to_string()))?;
        
    let reversal_id = ledger::reverse_journal_entry(&state.pg, original_id, &payload.reason, payload.created_by).await
        .map_err(AppError::Validation)?;
        
    Ok((StatusCode::OK, Json(serde_json::json!({ "reversal_id": reversal_id.to_string() }))))
}
