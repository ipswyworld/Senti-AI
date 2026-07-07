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
use senti_core::ledger::{self, JournalEntryRequest};
use uuid::Uuid;

pub async fn post_journal(
    State(state): State<AppState>,
    Json(payload): Json<JournalEntryRequest>,
) -> Result<impl IntoResponse, AppError> {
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
    Json(payload): Json<ReversalRequest>,
) -> Result<impl IntoResponse, AppError> {
    let original_id = Uuid::parse_str(&payload.journal_id)
        .map_err(|_| AppError::Validation("Invalid journal_id format".to_string()))?;
        
    let reversal_id = ledger::reverse_journal_entry(&state.pg, original_id, &payload.reason, payload.created_by).await
        .map_err(AppError::Validation)?;
        
    Ok((StatusCode::OK, Json(serde_json::json!({ "reversal_id": reversal_id.to_string() }))))
}
