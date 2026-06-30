// backend/src/api/middleware/mtls.rs
// mTLS verification middleware — validates client certificates on every internal call

use axum::{
    extract::Request,
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Json, Response},
};
use serde_json::json;
use std::collections::HashSet;
use tracing::warn;

// Services allowed to call the control plane internally
const ALLOWED_SERVICE_CNS: &[&str] = &[
    "senti-fee-engine.senti.internal",
    "senti-ml-worker.senti.internal",
    "senti-erp-engine.senti.internal",
    "senti-business-engine.senti.internal",
    "senti-docgen.senti.internal",
    "senti-markets.senti.internal",
    "senti-mpesa.senti.internal",
    "senti-bank-import.senti.internal",
    "senti-currency.senti.internal",
    "senti-search.senti.internal",
    "senti-subscriptions.senti.internal",
    "senti-scheduled-jobs.senti.internal",
    "senti-validation-service.senti.internal",
];

pub async fn mtls_middleware(req: Request, next: Next) -> Response {
    // In production: extract verified CN from TLS layer (passed as header by reverse proxy)
    // The reverse proxy (nginx/envoy) verifies the cert against our CA and forwards:
    // X-Client-Cert-CN: senti-ml-worker.senti.internal
    // X-Client-Cert-Verified: SUCCESS
    // X-Client-Cert-Fingerprint: <sha256>

    let verified = req
        .headers()
        .get("X-Client-Cert-Verified")
        .and_then(|v| v.to_str().ok())
        .map(|v| v == "SUCCESS")
        .unwrap_or(false);

    let client_cn = req
        .headers()
        .get("X-Client-Cert-CN")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();

    // Internal-only paths require mTLS
    let path = req.uri().path();
    let is_internal = path.starts_with("/internal/");

    if is_internal {
        if !verified {
            warn!(path=%path, "mTLS required but cert not verified");
            return (
                StatusCode::UNAUTHORIZED,
                Json(json!({
                    "error":   "mtls_required",
                    "message": "Valid client certificate required for internal endpoints",
                })),
            ).into_response();
        }

        let allowed: HashSet<&str> = ALLOWED_SERVICE_CNS.iter().cloned().collect();
        if !allowed.contains(client_cn.as_str()) {
            warn!(cn=%client_cn, path=%path, "mTLS CN not in allowlist");
            return (
                StatusCode::FORBIDDEN,
                Json(json!({
                    "error":   "mtls_unauthorized",
                    "message": "Service not authorized for this endpoint",
                    "cn":      client_cn,
                })),
            ).into_response();
        }
    }

    next.run(req).await
}
