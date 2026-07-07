// core/api/src/api/handlers/payments.rs
// Rust payments route handlers

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use crate::AppState;
use crate::error::AppError;
use senti_core::payments::{
    self, STKPushRequest, B2CRequest, StatusRequest
};
use uuid::Uuid;

pub async fn stk_push(
    State(_state): State<AppState>,
    Json(payload): Json<STKPushRequest>,
) -> Result<impl IntoResponse, AppError> {
    let resp = payments::execute_stk_push(payload).await
        .map_err(AppError::Validation)?;
    
    Ok((StatusCode::OK, Json(resp)))
}

pub async fn b2c(
    State(_state): State<AppState>,
    Json(payload): Json<B2CRequest>,
) -> Result<impl IntoResponse, AppError> {
    let resp = payments::execute_b2c(payload).await
        .map_err(AppError::Validation)?;
        
    Ok((StatusCode::OK, Json(resp)))
}

pub async fn status(
    State(_state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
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
    Json(payload): Json<serde_json::Value>,
) -> Result<impl IntoResponse, AppError> {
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
                let _ = sqlx::query(
                    "UPDATE canonical_payments SET mpesa_receipt = $1, status = 'completed', amount = $2 WHERE checkout_request_id = $3"
                )
                .bind(&mpesa_receipt)
                .bind(amount)
                .bind(checkout_id)
                .execute(&state.pg)
                .await;
            }
        }
    }

    Ok((StatusCode::OK, Json(serde_json::json!({ "ResultCode": 0, "ResultDesc": "Accepted" }))))
}
