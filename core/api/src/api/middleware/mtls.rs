// backend/src/api/middleware/mtls.rs
// mTLS verification middleware — validates client certificates on every internal call
//
// Layer 9 #116: real multi-region fix. ALLOWED_SERVICE_CNS was a flat,
// un-region-aware list — confirmed by reading this file directly before
// this change — while scripts/security/pki/generate_ca_and_certs.sh's
// PKI_REGION_SUFFIX support already produces CNs shaped
// "senti-fee-engine.europe-west.senti.internal" for a second region. A
// region-suffixed cert would have always failed this allowlist check,
// even though it chains to the exact same trusted root CA as an
// unregioned one. is_allowed_cn() below strips an optional
// "<region>." segment before matching, rather than trying to enumerate
// every service×region combination up front.

use axum::{
    extract::Request,
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Json, Response},
};
use serde_json::json;
use std::collections::HashSet;
use tracing::warn;

// Services allowed to call the control plane internally — service
// identity only; region is stripped before this check (see
// is_allowed_cn), since the same service is equally trusted regardless
// of which region issued its cert.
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

/// Real region-aware CN check. A region-suffixed CN
/// ("senti-fee-engine.europe-west.senti.internal") is reduced to its
/// unregioned form ("senti-fee-engine.senti.internal") by dropping the
/// second-to-last dot-segment when the CN has one extra segment beyond
/// the expected "<service>.senti.internal" shape — then checked against
/// the same allowlist an unregioned CN already uses. A malformed CN
/// (wrong segment count entirely) is rejected outright rather than
/// guessed at.
fn is_allowed_cn(cn: &str, allowed: &HashSet<&str>) -> bool {
    if allowed.contains(cn) {
        return true; // unregioned CN, exact match — every pre-existing deployment's exact prior behavior
    }
    let parts: Vec<&str> = cn.split('.').collect();
    // Unregioned shape: ["senti-fee-engine", "senti", "internal"] (3 parts).
    // Regioned shape:   ["senti-fee-engine", "europe-west", "senti", "internal"] (4 parts).
    if parts.len() == 4 && parts[2] == "senti" && parts[3] == "internal" {
        let unregioned = format!("{}.senti.internal", parts[0]);
        return allowed.contains(unregioned.as_str());
    }
    false
}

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
        if !is_allowed_cn(&client_cn, &allowed) {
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

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    fn allowlist() -> HashSet<&'static str> {
        ALLOWED_SERVICE_CNS.iter().cloned().collect()
    }

    #[test]
    fn unregioned_cn_matches_exactly_as_before() {
        assert!(is_allowed_cn("senti-fee-engine.senti.internal", &allowlist()));
    }

    #[test]
    fn region_suffixed_cn_from_a_second_region_is_now_accepted() {
        assert!(is_allowed_cn("senti-fee-engine.europe-west.senti.internal", &allowlist()));
        assert!(is_allowed_cn("senti-ml-worker.na-east.senti.internal", &allowlist()));
    }

    #[test]
    fn unknown_service_name_is_rejected_even_with_a_valid_region_suffix() {
        assert!(!is_allowed_cn("senti-totally-untrusted.europe-west.senti.internal", &allowlist()));
    }

    #[test]
    fn malformed_cn_is_rejected_not_guessed_at() {
        assert!(!is_allowed_cn("not-a-real-cn", &allowlist()));
        assert!(!is_allowed_cn("senti-fee-engine.europe-west.wrong.suffix", &allowlist()));
        assert!(!is_allowed_cn("senti-fee-engine.too.many.region.segments.senti.internal", &allowlist()));
    }
}
