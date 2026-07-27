// core/api/src/adapters/currency_client.rs
//
// Track 3 Wave 3.3: multi-currency end-to-end wiring — a small, shared
// HTTP client over the already-real currency_worker.py (port 8311,
// `/currency/convert`), reusing the exact same `http://127.0.0.1:{port}`
// same-host convention `core::tools::executor::execute_python_tool`
// already uses for every other Python worker call, rather than inventing
// a second calling convention. Callers needing a converted amount (Wave
// 3.20's Decision Engine, Sentinel's large-transaction rule) go through
// this instead of talking to the worker directly.

use serde::Deserialize;
use crate::error::AppError;

const CURRENCY_WORKER_PORT: u16 = 8311;

#[derive(Debug, Deserialize)]
struct ConvertResponse {
    to_amount: Option<f64>,
    error:     Option<String>,
}

/// Converts `amount` from `from_ccy` to `to_ccy` via currency_worker.
/// Returns the original amount unchanged (no network call at all) when
/// `from_ccy` already equals `to_ccy` — the common case, and the one
/// that must never depend on the worker being reachable.
pub async fn convert(amount: f64, from_ccy: &str, to_ccy: &str) -> Result<f64, AppError> {
    if from_ccy.eq_ignore_ascii_case(to_ccy) {
        return Ok(amount);
    }

    // Same-host call to currency_worker.py — still needs a bound timeout, not just a bare
    // `Client::new()`; an unresponsive worker process would otherwise hang the caller forever.
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| AppError::Internal(format!("failed to build currency_worker HTTP client: {}", e)))?;
    let url = format!("http://127.0.0.1:{}/currency/convert", CURRENCY_WORKER_PORT);

    let resp = client.post(&url)
        .json(&serde_json::json!({ "amount": amount, "from_ccy": from_ccy, "to_ccy": to_ccy }))
        .send()
        .await
        .map_err(|e| AppError::Internal(format!("currency_worker unreachable: {}", e)))?;

    let parsed: ConvertResponse = resp.json().await
        .map_err(|e| AppError::Internal(format!("currency_worker returned an unparseable response: {}", e)))?;

    if let Some(err) = parsed.error {
        return Err(AppError::Internal(format!("currency conversion failed ({} -> {}): {}", from_ccy, to_ccy, err)));
    }

    parsed.to_amount.ok_or_else(|| AppError::Internal(
        format!("currency_worker returned neither to_amount nor error for {} -> {}", from_ccy, to_ccy)
    ))
}

/// Convenience wrapper for the overwhelmingly common case of converting
/// into KES (Sentinel's thresholds, most reporting, are KES-denominated
/// today).
pub async fn convert_to_kes(amount: f64, from_ccy: &str) -> Result<f64, AppError> {
    convert(amount, from_ccy, "KES").await
}
