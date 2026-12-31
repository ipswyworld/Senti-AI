// core/api/src/api/handlers/momo.rs
//
// Track 3 Wave 3.4: MTN MoMo route handlers — the same thin-wrapper
// shape as `payments.rs`'s M-Pesa handlers (stk_push/b2c/status/callback)
// over `senti_core::momo`.

use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    Json,
};
use crate::AppState;
use crate::error::AppError;
use crate::idempotency;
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

/// Idempotency-protected: same real risk as payments::stk_push - a client retry without this
/// would fire a second request-to-pay against the customer.
pub async fn request_to_pay(
    State(state): State<AppState>,
    claims: crate::auth::Claims,
    headers: HeaderMap,
    Json(payload): Json<RequestToPayRequest>,
) -> Result<(StatusCode, Json<serde_json::Value>), AppError> {
    let idem_key = idempotency::scoped(&claims.tenant_key(), &idempotency::extract_key(&headers).map_err(AppError::Validation)?);
    match idempotency::begin(&state.pg, "momo.request_to_pay", &idem_key).await.map_err(AppError::Internal)? {
        idempotency::Outcome::Replay(status, body) => return Ok((status, Json(body))),
        idempotency::Outcome::Conflict => return Err(AppError::Conflict(
            "A request with this idempotency key is already being processed".to_string()
        )),
        idempotency::Outcome::Proceed => {}
    }

    let amount = payload.amount;
    let currency = payload.currency.clone();
    let external_id = payload.external_id.clone();

    let resp = match momo::execute_request_to_pay(payload).await {
        Ok(r) => r,
        Err(e) => {
            idempotency::abandon(&state.pg, "momo.request_to_pay", &idem_key).await;
            return Err(AppError::Validation(e));
        }
    };

    // Same fix as payments::stk_push - without this row, callback's
    // correlation check (WHERE reference = $x AND status = 'pending')
    // could never match anything real. tenant_id now captured too (real
    // gap found alongside the status IDOR fix below - without it, every
    // MoMo payment row had no owner to check status requests against).
    if resp.success {
        if let Err(e) = sqlx::query(
            "INSERT INTO canonical_payments (amount, currency, date, method, reference, status, tenant_id) \
             VALUES ($1, $2, CURRENT_DATE, 'momo', $3, 'pending', $4)"
        )
        .bind(amount)
        .bind(&currency)
        .bind(&resp.reference_id)
        .bind(&claims.tenant_id)
        .execute(&state.pg)
        .await
        {
            tracing::error!(error = %e, reference_id = %resp.reference_id, external_id = %external_id, "Failed to record pending MoMo payment");
        }
    }

    let resp_value = serde_json::to_value(&resp).unwrap_or(serde_json::Value::Null);
    idempotency::complete(&state.pg, "momo.request_to_pay", &idem_key, StatusCode::OK, &resp_value).await;
    Ok((StatusCode::OK, Json(resp_value)))
}

/// Idempotency-protected: a retried transfer would otherwise double-pay the recipient - this
/// endpoint previously had no protection at all, not even the pending-row pattern its sibling
/// request_to_pay uses.
pub async fn transfer(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<TransferRequest>,
) -> Result<(StatusCode, Json<serde_json::Value>), AppError> {
    let idem_key = idempotency::extract_key(&headers).map_err(AppError::Validation)?;
    match idempotency::begin(&state.pg, "momo.transfer", &idem_key).await.map_err(AppError::Internal)? {
        idempotency::Outcome::Replay(status, body) => return Ok((status, Json(body))),
        idempotency::Outcome::Conflict => return Err(AppError::Conflict(
            "A request with this idempotency key is already being processed".to_string()
        )),
        idempotency::Outcome::Proceed => {}
    }

    let resp = match momo::execute_transfer(payload).await {
        Ok(r) => r,
        Err(e) => {
            idempotency::abandon(&state.pg, "momo.transfer", &idem_key).await;
            return Err(AppError::Validation(e));
        }
    };

    let resp_value = serde_json::to_value(&resp).unwrap_or(serde_json::Value::Null);
    idempotency::complete(&state.pg, "momo.transfer", &idem_key, StatusCode::OK, &resp_value).await;
    Ok((StatusCode::OK, Json(resp_value)))
}

/// SECURITY FIX (real IDOR, found by audit): previously no auth at all -
/// any caller could poll the status of any MoMo reference_id, including
/// other tenants'. Verifies the reference belongs to the caller's own
/// tenant (via canonical_payments.reference, the same column
/// request_to_pay's INSERT above writes to) before proxying to MTN.
pub async fn status(
    State(state): State<AppState>,
    claims: crate::auth::Claims,
    Path(reference_id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let tenant_id = claims.tenant_id.clone().ok_or_else(|| {
        AppError::Auth("Transaction status lookup requires a business/institutional tenant context".to_string())
    })?;
    let owned: Option<uuid::Uuid> = sqlx::query_scalar!(
        "SELECT canonical_id FROM canonical_payments WHERE reference = $1 AND tenant_id = $2",
        reference_id, tenant_id,
    )
    .fetch_optional(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    if owned.is_none() {
        return Err(AppError::NotFound("Transaction not found in this workspace".to_string()));
    }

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
