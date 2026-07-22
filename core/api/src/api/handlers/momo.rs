// core/api/src/api/handlers/momo.rs
//
// Track 3 Wave 3.4: MTN MoMo route handlers — the same thin-wrapper
// shape as `payments.rs`'s M-Pesa handlers (stk_push/b2c/status/callback)
// over `senti_core::momo`.

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use crate::AppState;
use crate::error::AppError;
use senti_core::momo::{self, RequestToPayRequest, TransferRequest};

/// Same shared-secret pattern as payments.rs's CallbackAuth - MTN MoMo's
/// callback subscription doesn't offer request signing either, so a
/// secret embedded in the registered callback URL is the real defense.
#[derive(serde::Deserialize)]
pub struct CallbackAuth {
    key: Option<String>,
}

fn verify_callback_secret(provided: &Option<String>, env_var: &str) -> Result<(), AppError> {
    let expected = std::env::var(env_var).unwrap_or_default();
    if expected.is_empty() {
        tracing::warn!("{} not set - inbound payment callback accepted with no shared-secret check", env_var);
        return Ok(());
    }
    match provided {
        Some(p) if p.as_bytes().len() == expected.as_bytes().len()
            && p.as_bytes().iter().zip(expected.as_bytes()).fold(0u8, |acc, (a, b)| acc | (a ^ b)) == 0 =>
            Ok(()),
        _ => {
            tracing::warn!("Rejected inbound payment callback: missing or invalid shared-secret key param");
            Err(AppError::Auth("Invalid callback authorization".to_string()))
        }
    }
}

pub async fn request_to_pay(
    State(state): State<AppState>,
    Json(payload): Json<RequestToPayRequest>,
) -> Result<impl IntoResponse, AppError> {
    let amount = payload.amount;
    let currency = payload.currency.clone();
    let external_id = payload.external_id.clone();

    let resp = momo::execute_request_to_pay(payload).await
        .map_err(AppError::Validation)?;

    // Same fix as payments::stk_push - without this row, callback's
    // correlation check (WHERE reference = $x AND status = 'pending')
    // could never match anything real.
    if resp.success {
        if let Err(e) = sqlx::query(
            "INSERT INTO canonical_payments (amount, currency, date, method, reference, status) \
             VALUES ($1, $2, CURRENT_DATE, 'momo', $3, 'pending')"
        )
        .bind(amount)
        .bind(&currency)
        .bind(&resp.reference_id)
        .execute(&state.pg)
        .await
        {
            tracing::error!(error = %e, reference_id = %resp.reference_id, external_id = %external_id, "Failed to record pending MoMo payment");
        }
    }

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
    Query(auth): Query<CallbackAuth>,
    Json(payload): Json<serde_json::Value>,
) -> Result<impl IntoResponse, AppError> {
    verify_callback_secret(&auth.key, "MOMO_CALLBACK_SECRET")?;

    tracing::info!(callback_payload = %payload, "MTN MoMo callback received");

    let status = payload.get("status").and_then(|v| v.as_str()).unwrap_or("");
    let reference_id = payload.get("referenceId").and_then(|v| v.as_str()).unwrap_or("");
    let financial_transaction_id = payload.get("financialTransactionId").and_then(|v| v.as_str()).unwrap_or("");

    if status == "SUCCESSFUL" && !reference_id.is_empty() {
        // `external_receipt` (Track 3 Wave 3.4) rather than `mpesa_receipt`
        // — that column is M-Pesa-specific per its own schema comment.
        // Same correlation-then-transition pattern as payments.rs's fix:
        // only update a row this system created and is still 'pending',
        // and no longer swallow the query result - a mismatched
        // referenceId is logged as a possible forged/replayed callback
        // instead of silently doing nothing.
        match sqlx::query(
            "UPDATE canonical_payments SET external_receipt = $1, status = 'completed' \
             WHERE reference = $2 AND status = 'pending'"
        )
        .bind(financial_transaction_id)
        .bind(reference_id)
        .execute(&state.pg)
        .await
        {
            Ok(result) if result.rows_affected() == 0 => {
                tracing::warn!(
                    reference_id = %reference_id,
                    "MoMo callback did not match any pending canonical_payments row - \
                     possible replay, forged callback, or the row was never created"
                );
            }
            Ok(_) => {}
            Err(e) => {
                tracing::error!(error = %e, reference_id = %reference_id, "Failed to record MoMo callback");
            }
        }
    }

    Ok((StatusCode::OK, Json(serde_json::json!({ "received": true }))))
}
