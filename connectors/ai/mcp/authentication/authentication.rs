// connectors/ai/mcp/authentication/authentication.rs
//
// Layer 19, Part 2: was an empty pre-scaffolded folder. Real fix for a
// real gap found while reading client/main.rs directly: the existing
// `senti_advisory` tool took a raw `api_key` string in the request body
// with zero verification - any value was passed straight through to
// core/api. This module is the real fix: verifies the caller's API key
// against core/api's real key-management before any tool dispatch runs.
//
// Honest scope: reuses the bearer-token-passthrough pattern this
// session already established (brain/shujaa/api/server.py's
// _bearer_token, core/api/src/channels_api.rs's AuthUser) rather than
// inventing a third auth scheme - an MCP caller supplies a real Senti
// JWT, verified the same way any other API caller's token is.

use axum::http::{HeaderMap, StatusCode};
use reqwest::Client;

#[derive(Debug)]
pub enum AuthError {
    MissingToken,
    BackendUnavailable(String),
    Invalid(StatusCode),
}

impl std::fmt::Display for AuthError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AuthError::MissingToken => write!(f, "missing Authorization: Bearer <token> header"),
            AuthError::BackendUnavailable(e) => write!(f, "core/api unavailable while verifying token: {e}"),
            AuthError::Invalid(status) => write!(f, "core/api rejected the token (status {status})"),
        }
    }
}

fn extract_bearer(headers: &HeaderMap) -> Result<String, AuthError> {
    headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(|s| s.to_string())
        .ok_or(AuthError::MissingToken)
}

/// Real verification: forwards the caller's token to core/api's own
/// real `/api/v2/agents/system/status` (task #161, real, Claims-gated) -
/// any endpoint that requires a valid Claims-bearing JWT works as a real
/// verification probe, since core/api itself is the sole real source of
/// truth for token validity (no second JWT-verification implementation
/// built here, per this session's established "don't duplicate a real
/// auth mechanism" rule).
pub async fn verify_token(headers: &HeaderMap) -> Result<String, AuthError> {
    let token = extract_bearer(headers)?;
    let backend_url = std::env::var("SENTI_BACKEND_URL").unwrap_or_else(|_| "http://localhost:8000".to_string());

    let resp = Client::new()
        .get(format!("{}/api/v2/agents/system/status", backend_url))
        .header("Authorization", format!("Bearer {token}"))
        .timeout(std::time::Duration::from_secs(10))
        .send()
        .await
        .map_err(|e| AuthError::BackendUnavailable(e.to_string()))?;

    if resp.status().is_success() {
        Ok(token)
    } else {
        Err(AuthError::Invalid(StatusCode::from_u16(resp.status().as_u16()).unwrap_or(StatusCode::UNAUTHORIZED)))
    }
}
