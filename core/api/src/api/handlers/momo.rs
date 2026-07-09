// core/api/src/api/handlers/momo.rs
//
// Track 3 Wave 3.4: MTN MoMo route handlers — the same thin-wrapper
// shape as `payments.rs`'s M-Pesa handlers (stk_push/b2c/status/callback)
// over `senti_core::momo`.

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use crate::AppState;
use crate::error::AppError;
use senti_core::momo::{self, RequestToPayRequest, TransferRequest};

pub async fn request_to_pay(
    State(_state): State<AppState>,
    Json(payload): Json<RequestToPayRequest>,
) -> Result<impl IntoResponse, AppError> {
    let resp = momo::execute_request_to_pay(payload).await
        .map_err(AppError::Validation)?;

    Ok((StatusCode::OK, Json(resp)))
}

pub async fn transfer(
    State(_state): State<AppState>,
    Json(payload): Json<TransferRequest>,
) -> Result<impl IntoResponse, AppError> {
    let resp = momo::execute_transfer(payload).await
        .map_err(AppError::Validation)?;

    Ok((StatusCode::OK, Json(resp)))
}

pub async fn status(
    State(_state): State<AppState>,
    Path(reference_id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let resp = momo::check_request_to_pay_status(&reference_id).await
        .map_err(AppError::Validation)?;

    Ok((StatusCode::OK, Json(resp)))
}

/// MoMo's asynchronous callback (configured via a callback URL at
/// subscription time) — an alternative to polling `status` above. Kept
/// deliberately parallel to `payments::callback`'s canonical_payments
/// update, using the same runtime (non-macro) `sqlx::query` form that
/// file already uses for its own UPDATE.
pub async fn callback(
    State(state): State<AppState>,
    Json(payload): Json<serde_json::Value>,
) -> Result<impl IntoResponse, AppError> {
    tracing::info!(callback_payload = %payload, "MTN MoMo callback received");

    let status = payload.get("status").and_then(|v| v.as_str()).unwrap_or("");
    let reference_id = payload.get("referenceId").and_then(|v| v.as_str()).unwrap_or("");
    let financial_transaction_id = payload.get("financialTransactionId").and_then(|v| v.as_str()).unwrap_or("");

    if status == "SUCCESSFUL" && !reference_id.is_empty() {
        // `external_receipt` (Track 3 Wave 3.4) rather than `mpesa_receipt`
        // — that column is M-Pesa-specific per its own schema comment.
        let _ = sqlx::query(
            "UPDATE canonical_payments SET external_receipt = $1, status = 'completed' WHERE reference = $2"
        )
        .bind(financial_transaction_id)
        .bind(reference_id)
        .execute(&state.pg)
        .await;
    }

    Ok((StatusCode::OK, Json(serde_json::json!({ "received": true }))))
}
