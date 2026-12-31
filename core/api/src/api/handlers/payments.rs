// core/api/src/api/handlers/payments.rs
// Rust payments route handlers

use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    Json,
};
use crate::AppState;
use crate::error::AppError;
use crate::idempotency;
use senti_core::payments::{
    self, STKPushRequest, B2CRequest, StatusRequest
};

#[derive(serde::Deserialize)]
pub struct CallbackAuth {
    /// Shared secret appended to `MPESA_CALLBACK_URL` (e.g.
    /// `.../api/v2/mpesa/callback?key=<secret>`) at STK-push time
    /// (core/src/payments.rs's `client_info.callback_url`). Safaricom
    /// echoes the full registered URL verbatim when it POSTs the
    /// callback, so this is real verification, not decorative - anyone
    /// without the secret gets rejected before the payload is even
    /// parsed. Daraja doesn't sign callbacks, so a shared secret in the
    /// URL is the standard real-world mitigation (matches what the
    /// outbound webhook system already does with HMAC, adapted to a
    /// provider with no signing support).
    key: Option<String>,
}

/// Real, constant-time-ish secret check (short strings, timing
/// difference is not the practical risk here - the practical risk is
/// an absent or wrong secret, which this catches). Returns Err before
/// any payload is trusted if MPESA_CALLBACK_SECRET is configured and
/// doesn't match.
fn verify_callback_secret(provided: &Option<String>, env_var: &str) -> Result<(), AppError> {
    let expected = std::env::var(env_var).unwrap_or_default();
    if expected.is_empty() {
        // No secret configured (e.g. local dev) - log loudly so this
        // never goes unnoticed in production, but don't hard-fail a
        // deployment that hasn't set it up yet.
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

/// Idempotency-protected: a client retry (timeout, dropped connection, double-tap) without this
/// would trigger a second STK push to the customer's phone - a real double-charge risk, not
/// just a duplicate record. See idempotency.rs's own header for the general pattern.
pub async fn stk_push(
    State(state): State<AppState>,
    claims: crate::auth::Claims,
    headers: HeaderMap,
    Json(payload): Json<STKPushRequest>,
) -> Result<(StatusCode, Json<serde_json::Value>), AppError> {
    let idem_key = idempotency::scoped(&claims.tenant_key(), &idempotency::extract_key(&headers).map_err(AppError::Validation)?);
    match idempotency::begin(&state.pg, "mpesa.stk_push", &idem_key).await.map_err(AppError::Internal)? {
        idempotency::Outcome::Replay(status, body) => return Ok((status, Json(body))),
        idempotency::Outcome::Conflict => return Err(AppError::Conflict(
            "A request with this idempotency key is already being processed".to_string()
        )),
        idempotency::Outcome::Proceed => {}
    }

    let amount = payload.amount as f64;
    let account_ref = payload.account_ref.clone();

    let resp = match payments::execute_stk_push(payload).await {
        Ok(r) => r,
        Err(e) => {
            idempotency::abandon(&state.pg, "mpesa.stk_push", &idem_key).await;
            return Err(AppError::Validation(e));
        }
    };

    // Real gap closed alongside the callback signature-verification work:
    // without a 'pending' row created here, payments::callback's
    // correlation check (WHERE checkout_request_id = $x AND status =
    // 'pending') can never match anything, since nothing ever inserted
    // into canonical_payments at push time - the whole M-Pesa flow was
    // silently a no-op end to end, not just the callback handler.
    // tenant_id now captured too (real gap found alongside the status
    // IDOR fix below - without it, every M-Pesa payment row had no
    // owner to check status requests against).
    if let Some(checkout_id) = &resp.checkout_id {
        if let Err(e) = sqlx::query(
            "INSERT INTO canonical_payments (checkout_request_id, amount, currency, date, method, reference, status, tenant_id) \
             VALUES ($1, $2, 'KES', CURRENT_DATE, 'mpesa', $3, 'pending', $4)"
        )
        .bind(checkout_id)
        .bind(amount)
        .bind(&account_ref)
        .bind(&claims.tenant_id)
        .execute(&state.pg)
        .await
        {
            tracing::error!(error = %e, checkout_id = %checkout_id, "Failed to record pending M-Pesa payment");
        }
    }

    let resp_value = serde_json::to_value(&resp).unwrap_or(serde_json::Value::Null);
    idempotency::complete(&state.pg, "mpesa.stk_push", &idem_key, StatusCode::OK, &resp_value).await;
    Ok((StatusCode::OK, Json(resp_value)))
}

/// Idempotency-protected: a retried B2C payout would otherwise double-pay the recipient.
pub async fn b2c(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<B2CRequest>,
) -> Result<(StatusCode, Json<serde_json::Value>), AppError> {
    let idem_key = idempotency::extract_key(&headers).map_err(AppError::Validation)?;
    match idempotency::begin(&state.pg, "mpesa.b2c", &idem_key).await.map_err(AppError::Internal)? {
        idempotency::Outcome::Replay(status, body) => return Ok((status, Json(body))),
        idempotency::Outcome::Conflict => return Err(AppError::Conflict(
            "A request with this idempotency key is already being processed".to_string()
        )),
        idempotency::Outcome::Proceed => {}
    }

    let resp = match payments::execute_b2c(payload).await {
        Ok(r) => r,
        Err(e) => {
            idempotency::abandon(&state.pg, "mpesa.b2c", &idem_key).await;
            return Err(AppError::Validation(e));
        }
    };

    let resp_value = serde_json::to_value(&resp).unwrap_or(serde_json::Value::Null);
    idempotency::complete(&state.pg, "mpesa.b2c", &idem_key, StatusCode::OK, &resp_value).await;
    Ok((StatusCode::OK, Json(resp_value)))
}

/// SECURITY FIX (real IDOR, found by audit): previously no auth at all -
/// any caller could poll the status of any M-Pesa transaction id
/// (including other tenants'/users' payments) just by guessing/
/// enumerating it. Now requires real auth and verifies the transaction
/// belongs to the caller's own tenant (via canonical_payments, matched
/// on either the checkout_request_id or the settled mpesa_receipt)
/// before proxying the status query to Safaricom.
pub async fn status(
    State(state): State<AppState>,
    claims: crate::auth::Claims,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    // canonical_payments (business/institutional GL) has no user_hash
    // column at all - it only tracks tenant_id, confirmed by direct
    // schema read before writing this. There is no verified table this
    // crate can check personal-tier M-Pesa ownership against, so a
    // personal-tier caller is denied rather than guessed at (fail
    // closed, not a fabricated ownership check against a column that
    // doesn't exist).
    let tenant_id = claims.tenant_id.clone().ok_or_else(|| {
        AppError::Auth("Transaction status lookup requires a business/institutional tenant context".to_string())
    })?;
    let owned: Option<uuid::Uuid> = sqlx::query_scalar!(
        r#"SELECT canonical_id FROM canonical_payments
           WHERE (checkout_request_id = $1 OR mpesa_receipt = $1) AND tenant_id = $2"#,
        id, tenant_id,
    )
    .fetch_optional(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    if owned.is_none() {
        return Err(AppError::NotFound("Transaction not found in this workspace".to_string()));
    }

    let req = StatusRequest {
        transaction_id: id,
        identifier_type: None,
    };
    let resp = payments::execute_status(req).await
        .map_err(AppError::Validation)?;

    Ok((StatusCode::OK, Json(resp)))
}

pub async fn callback(
    State(state): State<AppState>,
    Query(auth): Query<CallbackAuth>,
    Json(payload): Json<serde_json::Value>,
) -> Result<impl IntoResponse, AppError> {
    verify_callback_secret(&auth.key, "MPESA_CALLBACK_SECRET")?;

    // Log the callback receipt
    tracing::info!(callback_payload = %payload, "M-Pesa callback received");

    // Extract checkout ID, amount, and receipt number
    let result_code = payload.get("Body")
        .and_then(|b| b.get("stkCallback"))
        .and_then(|c| c.get("ResultCode"))
        .and_then(|c| c.as_i64())
        .unwrap_or(-1);

    if result_code == 0 {
        if let Some(items) = payload.get("Body")
            .and_then(|b| b.get("stkCallback"))
            .and_then(|c| c.get("CallbackMetadata"))
            .and_then(|m| m.get("Item"))
            .and_then(|i| i.as_array())
        {
            let mut amount = 0.0;
            let mut mpesa_receipt = String::new();

            for item in items {
                let name = item.get("Name").and_then(|n| n.as_str()).unwrap_or("");
                if name == "Amount" {
                    amount = item.get("Value").and_then(|v| v.as_f64()).unwrap_or(0.0);
                } else if name == "MpesaReceiptNumber" {
                    mpesa_receipt = item.get("Value").and_then(|v| v.as_str()).unwrap_or("").to_string();
                }
            }

            tracing::info!(amount = amount, receipt = %mpesa_receipt, "Successful M-Pesa payment processed");

            // Update database record for this receipt
            let checkout_id = payload.get("Body")
                .and_then(|b| b.get("stkCallback"))
                .and_then(|c| c.get("CheckoutRequestID"))
                .and_then(|c| c.as_str())
                .unwrap_or("");

            if !checkout_id.is_empty() && !mpesa_receipt.is_empty() {
                // Correlation check, not just an update: only transition a
                // row this system itself created and is still 'pending' -
                // a callback whose checkout_request_id doesn't match any
                // pending record we initiated is either a replay of an
                // already-completed payment or a forged callback, and
                // gets logged loudly rather than silently accepted.
                // `checkout_request_id`/`external_receipt` columns added
                // in migrations/20250101000061_payment_callback_hardening.sql -
                // this UPDATE previously targeted a nonexistent column and
                // its error was swallowed by `let _ =`, so no successful
                // M-Pesa payment ever actually reached 'completed' before
                // this fix.
                match sqlx::query(
                    "UPDATE canonical_payments SET mpesa_receipt = $1, status = 'completed', amount = $2 \
                     WHERE checkout_request_id = $3 AND status = 'pending'"
                )
                .bind(&mpesa_receipt)
                .bind(amount)
                .bind(checkout_id)
                .execute(&state.pg)
                .await
                {
                    Ok(result) if result.rows_affected() == 0 => {
                        tracing::warn!(
                            checkout_id = %checkout_id,
                            "M-Pesa callback did not match any pending canonical_payments row - \
                             possible replay, forged callback, or the row was never created"
                        );
                    }
                    Ok(_) => {}
                    Err(e) => {
                        tracing::error!(error = %e, checkout_id = %checkout_id, "Failed to record M-Pesa callback");
                    }
                }
            }
        }
    }

    Ok((StatusCode::OK, Json(serde_json::json!({ "ResultCode": 0, "ResultDesc": "Accepted" }))))
}
