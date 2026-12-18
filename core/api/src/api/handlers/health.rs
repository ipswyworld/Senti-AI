use axum::{Json, extract::State, response::IntoResponse, http::StatusCode};
use serde_json::{json, Value};
use crate::AppState;
use crate::observability::metrics;

pub async fn health_check(State(state): State<AppState>) -> Json<Value> {
    let pg_ok = sqlx::query("SELECT 1").fetch_one(&state.pg).await.is_ok();
    let redis_ok = async {
        let mut conn = state.redis.get().await.ok()?;
        deadpool_redis::redis::cmd("PING")
            .query_async::<_, String>(&mut conn).await.ok()
            .map(|r| r == "PONG")
    }.await.unwrap_or(false);

    let status = if pg_ok && redis_ok { "ok" }
                 else if pg_ok        { "degraded" }
                 else                 { "unhealthy" };

    Json(json!({
        "status":   status,
        "version":  "2.0.0",
        "env":      state.config.env,
        "services": {
            "postgres": if pg_ok    { "up" } else { "down" },
            "redis":    if redis_ok { "up" } else { "down" },
        },
        "active_ws_threads": crate::api::ws::hub::active_threads(),
    }))
}

/// Prometheus metrics endpoint.
///
/// A-60: the scraper presents `Authorization: Bearer <METRICS_SCRAPE_TOKEN>`. The route is on the RLS no-JWT list
/// (Prometheus has no user login), so this token is its only check, and it fails closed: with the variable unset or
/// shorter than 16 characters nobody can read the metrics. Before, any logged-in customer could read operator data
/// (request rates, error counts, route names), and Prometheus itself could not scrape because it has no JWT.
pub async fn metrics_handler(headers: axum::http::HeaderMap) -> axum::response::Response {
    let expected = std::env::var("METRICS_SCRAPE_TOKEN").unwrap_or_default();
    let presented = headers.get(axum::http::header::AUTHORIZATION).and_then(|v| v.to_str().ok());
    if !metrics_authorized(presented, &expected) {
        return (StatusCode::UNAUTHORIZED, Json(json!({"error": "metrics_token_required"}))).into_response();
    }
    (
        StatusCode::OK,
        [("Content-Type", "text/plain; version=0.0.4")],
        metrics::render(),
    ).into_response()
}

/// Shortest scrape token accepted; a configured token shorter than this disables the endpoint.
const MIN_SCRAPE_TOKEN_LEN: usize = 16;

/// True when `authorization` is exactly `Bearer <expected>` (constant-time on the token) and `expected` is long
/// enough to be a real secret.
pub fn metrics_authorized(authorization: Option<&str>, expected: &str) -> bool {
    use subtle::ConstantTimeEq;
    if expected.len() < MIN_SCRAPE_TOKEN_LEN {
        return false;
    }
    let Some(token) = authorization.and_then(|h| h.strip_prefix("Bearer ")) else { return false };
    token.len() == expected.len() && bool::from(token.as_bytes().ct_eq(expected.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::metrics_authorized;

    const TOKEN: &str = "scrape-token-0123456789";

    #[test]
    fn right_token_is_accepted() {
        assert!(metrics_authorized(Some(&format!("Bearer {TOKEN}")), TOKEN));
    }

    #[test]
    fn wrong_missing_or_malformed_token_is_refused() {
        const ONE_CHAR_OFF: &str = "scrape-token-0123456788";
        const ONE_CHAR_SHORT: &str = "scrape-token-012345678";
        assert!(!metrics_authorized(None, TOKEN));
        assert!(!metrics_authorized(Some(&format!("Bearer {ONE_CHAR_OFF}")), TOKEN));
        assert!(!metrics_authorized(Some(&format!("Bearer {ONE_CHAR_SHORT}")), TOKEN));
        assert!(!metrics_authorized(Some(TOKEN), TOKEN));
        assert!(!metrics_authorized(Some(&format!("Basic {TOKEN}")), TOKEN));
    }

    #[test]
    fn unset_or_short_token_disables_the_endpoint() {
        assert!(!metrics_authorized(Some("Bearer "), ""));
        assert!(!metrics_authorized(Some("Bearer short"), "short"));
    }
}
