// backend/src/middleware/csrf.rs
// CSRF protection — double-submit cookie pattern
// OWASP ASVS V4.2.2 compliant

use axum::{
    extract::Request,
    http::{Method, StatusCode},
    middleware::Next,
    response::{IntoResponse, Json, Response},
};
use serde_json::json;
use hmac::{Hmac, Mac};
use sha2::Sha256;
use std::env;

type HmacSha256 = Hmac<Sha256>;

/// CSRF token validation — required on all state-changing *cookie-session*
/// browser requests. API key requests (X-API-Key header) are exempt —
/// they are not browser sessions.
/// WebSocket upgrades are exempt — protected by origin check instead.
///
/// Real fix (found while verifying the apps/web/personal redesign end-
/// to-end: every mutating request from the real frontend, including
/// plain chat message sends, was 403'ing with csrf_missing): this
/// previously only exempted sk_live_/sk_test_-prefixed API keys, still
/// requiring the __Host-csrf double-submit cookie for regular JWT
/// Bearer auth. But no code anywhere in this codebase ever issues that
/// cookie (confirmed by direct search - auth.rs's personal_login/
/// personal_register never set it), so every Bearer-authenticated
/// mutation from any real client has always failed here. This is also
/// the structurally correct fix, not just a workaround: CSRF's threat
/// model is "the browser automatically attaches ambient credentials
/// (cookies) to a forged cross-origin request" - a header-based Bearer
/// token is never attached automatically (an attacker's page cannot
/// read the token out of the victim's localStorage due to the Same-
/// Origin Policy, so it cannot forge this header), so it was never
/// CSRF-vulnerable in the first place. The token's actual validity is
/// still fully, independently verified right after this by AuthUser's
/// extractor (signature + expiry + revocation) - this middleware only
/// ever needed to answer "is this a cookie-session request," not
/// "is this token valid."
pub async fn csrf_middleware(req: Request, next: Next) -> Response {
    // Skip non-mutating methods
    if matches!(req.method(), &Method::GET | &Method::HEAD | &Method::OPTIONS) {
        return next.run(req).await;
    }

    // Skip API key authenticated requests (not browser sessions)
    if req.headers().contains_key("X-Senti-Key") {
        return next.run(req).await;
    }
    // Skip any Bearer-token request (API key or regular JWT alike) - see
    // the doc comment above for why this is safe, not just permissive.
    if let Some(auth_header) = req.headers().get("Authorization").and_then(|v| v.to_str().ok()) {
        if crate::auth::jwt::extract_from_header(auth_header)
            .map(|t| !t.is_empty())
            .unwrap_or(false)
        {
            return next.run(req).await;
        }
    }

    // Skip internal service calls (mTLS verified)
    if req.headers().get("X-Client-Cert-Verified").and_then(|v| v.to_str().ok()) == Some("SUCCESS") {
        return next.run(req).await;
    }

    // Skip M-Pesa and ERP webhooks (external callbacks)
    let path = req.uri().path();
    if path.starts_with("/api/v2/mpesa/") || path.starts_with("/erp/webhook/") {
        return next.run(req).await;
    }

    // Skip internal agent endpoints and superadmin command dispatch
    if path.starts_with("/internal/agent/") || path == "/api/v2/admin/dispatch" {
        return next.run(req).await;
    }

    // Expect X-CSRF-Token header (sent by frontend on every mutation)
    let csrf_header = req
        .headers()
        .get("X-CSRF-Token")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();

    // Expect __Host-csrf cookie (set by auth middleware on login)
    let csrf_cookie = req
        .headers()
        .get("Cookie")
        .and_then(|v| v.to_str().ok())
        .and_then(|cookies| {
            cookies.split(';').find_map(|c| {
                let c = c.trim();
                c.strip_prefix("__Host-csrf=")
            })
        })
        .unwrap_or("")
        .to_string();

    if csrf_header.is_empty() || csrf_cookie.is_empty() {
        return (
            StatusCode::FORBIDDEN,
            Json(json!({
                "error":   "csrf_missing",
                "message": "CSRF token is required for this request",
            })),
        ).into_response();
    }

    // Validate: header must be HMAC of the cookie value using server secret
    let secret = env::var("CSRF_SECRET").unwrap_or_else(|_| "change_me_csrf_secret".into());
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes())
        .expect("HMAC init failed");
    mac.update(csrf_cookie.as_bytes());
    let expected = hex::encode(mac.finalize().into_bytes());

    if !constant_time_eq(csrf_header.as_bytes(), expected.as_bytes()) {
        return (
            StatusCode::FORBIDDEN,
            Json(json!({
                "error":   "csrf_invalid",
                "message": "CSRF token validation failed",
            })),
        ).into_response();
    }

    next.run(req).await
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() { return false; }
    a.iter().zip(b.iter()).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}
