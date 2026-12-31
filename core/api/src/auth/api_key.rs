// core/api/src/auth/api_key.rs
//
// Developer API keys as a way to sign in (A-68).
//
// rls_context_middleware accepted only JWTs, so every key was answered 401 before a handler saw it. It now calls
// `authenticate` here, the one place a key becomes a caller; the AuthUser and Claims extractors read the result
// (`ApiKeyCaller`) from the request extensions. What a key may do is narrower than what its owner may do:
//
//   * the `read` permission (the default) covers GET plus the calculators, which are POST but change nothing;
//     anything else needs `write`;
//   * an sk_test_ key never writes: the developer docs promise that no real money moves with one;
//   * a key never manages accounts, keys, members, approvals or security, whatever its owner's role;
//   * the owner must still be a member of the workspace, with the role the route asks for. The role gate
//     (require_workspace_role) reads only JWTs and lets a request without one through, so it is checked here.

use axum::http::{HeaderMap, Method, StatusCode};
use axum::response::{IntoResponse, Json, Response};
use serde_json::json;

use crate::api::handlers::developer::{enforce_api_key_rate_limit, validate_api_key};
use crate::auth::jwt::{self, Claims};
use crate::middleware::require_workspace_role::member_role;
use crate::middleware::workspace_roles;
use crate::AppState;

/// The caller an API key stands for. Only `authenticate`'s caller inserts it.
#[derive(Clone, Debug)]
pub struct ApiKeyCaller(pub Claims);

/// Paths no key may use.
const NEVER: &[&str] = &[
    "/api/v2/admin/",
    "/api/v2/auth/",
    "/api/v2/team/",
    "/api/v2/tenant/",
    "/api/v2/security/",
    "/api/v2/approvals",
    "/api/v2/developer/keys",
    "/api/v2/developer/webhooks",
    "/internal/",
];

/// POST routes that only calculate.
const CALCULATORS: &[&str] = &["/api/v2/financial/", "/api/v2/currency/"];

fn is_key(token: &str) -> bool {
    token.starts_with("sk_live_") || token.starts_with("sk_test_")
}

fn bearer(headers: &HeaderMap) -> Option<&str> {
    headers.get("Authorization").and_then(|v| v.to_str().ok()).and_then(jwt::extract_from_header)
}

/// The API key on this request, if it carries one.
pub fn from_headers(headers: &HeaderMap) -> Option<&str> {
    headers
        .get("X-Senti-Key")
        .and_then(|v| v.to_str().ok())
        .or_else(|| bearer(headers).filter(|t| is_key(t)))
}

/// A key together with a sign-in token would let the gates judge one caller and the handler serve another.
fn is_ambiguous(headers: &HeaderMap) -> bool {
    headers.contains_key("X-Senti-Key") && headers.contains_key("Authorization")
}

/// Why this key may not make this call, or None if it may.
fn refusal(key: &str, permissions: &[String], method: &Method, path: &str) -> Option<&'static str> {
    if NEVER.iter().any(|p| path.starts_with(p)) {
        return Some("API keys cannot be used for account, team or security settings. Sign in instead.");
    }
    let has = |wanted: &str| permissions.iter().any(|p| p == wanted);
    let only_reads = matches!(*method, Method::GET | Method::HEAD)
        || (*method == Method::POST && CALCULATORS.iter().any(|p| path.starts_with(p)));
    if only_reads {
        return (!has("read") && !has("write")).then_some("This API key does not have the read permission.");
    }
    if key.starts_with("sk_test_") {
        return Some("Test keys can read and calculate, but cannot change anything. Use a live key.");
    }
    (!has("write")).then_some("This API key does not have the write permission.")
}

fn deny(status: StatusCode, error: &str, message: &str) -> Response {
    (status, Json(json!({ "error": error, "message": message }))).into_response()
}

/// Turns the key into the caller it stands for, or the response that refuses it.
pub async fn authenticate(
    state: &AppState,
    key: &str,
    headers: &HeaderMap,
    method: &Method,
    path: &str,
) -> Result<Claims, Response> {
    if is_ambiguous(headers) {
        return Err(deny(
            StatusCode::BAD_REQUEST,
            "two_credentials",
            "Send either an API key or a sign-in token, not both.",
        ));
    }
    // Owner pool: this runs before the request has a tenant, and the lookup is by the key's own hash.
    let Some(found) = validate_api_key(key, &state.pg_owner, &state.redis).await else {
        return Err(deny(StatusCode::UNAUTHORIZED, "invalid_api_key", "This API key is not valid or has expired."));
    };
    if !matches!(found.tier.as_str(), "personal" | "business" | "institutional") {
        return Err(deny(StatusCode::FORBIDDEN, "api_key_not_allowed", "This account cannot use API keys."));
    }
    if let Some(why) = refusal(key, &found.permissions, method, path) {
        return Err(deny(StatusCode::FORBIDDEN, "api_key_not_allowed", why));
    }

    if let Some(tenant_id) = found.tenant_id.as_deref() {
        let role = member_role(&state.pg_owner, &found.user_hash, tenant_id).await.map_err(|e| {
            tracing::error!(error = %e, "workspace role lookup for an API key failed");
            deny(StatusCode::SERVICE_UNAVAILABLE, "role_lookup_failed", "Please try again.")
        })?;
        let Some(role) = role else {
            return Err(deny(
                StatusCode::FORBIDDEN,
                "not_a_member",
                "The owner of this API key is no longer a member of the workspace.",
            ));
        };
        if let Some(required) = workspace_roles::required_role(method.as_str(), path) {
            if !workspace_roles::allows(&role, required) {
                return Err(deny(
                    StatusCode::FORBIDDEN,
                    "workspace_role_required",
                    &format!("This needs the {required} role or higher; the owner of this API key is {role}."),
                ));
            }
        }
    }

    enforce_api_key_rate_limit(found.key_id, found.rate_limit_rpm, found.rate_limit_rpd, &state.redis)
        .await
        .map_err(IntoResponse::into_response)?;

    let now = senti_chronos::Chronos.utc_now().timestamp();
    Ok(Claims {
        sub: found.user_hash,
        mode: found.tier.clone(),
        tier: found.tier,
        tenant_id: found.tenant_id,
        exp: now + 3600,
        iat: now,
        jti: String::new(),
        role: None,
        branch_id: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

    const LIVE: &str = "sk_live_abc";
    const TEST: &str = "sk_test_abc";

    fn perms(p: &[&str]) -> Vec<String> {
        p.iter().map(|s| s.to_string()).collect()
    }

    fn allowed(key: &str, p: &[&str], method: Method, path: &str) -> bool {
        refusal(key, &perms(p), &method, path).is_none()
    }

    #[test]
    fn a_read_key_reads_and_calculates_but_does_not_write() {
        assert!(allowed(LIVE, &["read"], Method::GET, "/api/v2/me/transactions"));
        assert!(allowed(LIVE, &["read"], Method::POST, "/api/v2/financial/paye"));
        assert!(!allowed(LIVE, &["read"], Method::POST, "/api/v2/me/transactions"));
        assert!(!allowed(LIVE, &["read"], Method::DELETE, "/api/v2/business-units/u1"));
        assert!(!allowed(LIVE, &[], Method::GET, "/api/v2/me/transactions"));
        assert!(allowed(LIVE, &["write"], Method::POST, "/api/v2/me/transactions"));
    }

    #[test]
    fn a_test_key_never_writes() {
        assert!(allowed(TEST, &["read"], Method::POST, "/api/v2/financial/vat"));
        assert!(!allowed(TEST, &["read", "write"], Method::POST, "/api/v2/payments/stk-push"));
    }

    #[test]
    fn no_key_reaches_account_or_security_settings() {
        for path in [
            "/api/v2/admin/tenants",
            "/api/v2/developer/keys",
            "/api/v2/tenant/users/invite",
            "/api/v2/approvals/1/approve",
            "/api/v2/security/abac/grant-clearance",
        ] {
            assert!(!allowed(LIVE, &["read", "write"], Method::POST, path), "{path}");
        }
        assert!(allowed(LIVE, &["read"], Method::GET, "/api/v2/developer/usage"));
    }

    #[test]
    fn finds_the_key_and_spots_two_credentials() {
        let mut h = HeaderMap::new();
        h.insert("Authorization", HeaderValue::from_static("Bearer eyJhbGciOi"));
        assert_eq!(from_headers(&h), None);
        h.insert("X-Senti-Key", HeaderValue::from_static(LIVE));
        assert_eq!(from_headers(&h), Some(LIVE));
        assert!(is_ambiguous(&h));

        let mut b = HeaderMap::new();
        b.insert("Authorization", HeaderValue::from_static("Bearer sk_live_abc"));
        assert_eq!(from_headers(&b), Some(LIVE));
        assert!(!is_ambiguous(&b));
    }
}
