// core/api/src/api/middleware/ip_block.rs
//
// Real IPS enforcement (task #319, audit gap: "IPS MISSING beyond WAF
// blocking"). Checks blocked_ips (populated by
// core/api/src/security_center.rs::raise_alert_if_new when the real
// auth-failure-burst rule fires) on every request and rejects with 403
// if the caller's IP is currently blocked.

use axum::{
    extract::{Request, State},
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use crate::AppState;

/// Same X-Forwarded-For extraction convention already used elsewhere in
/// this codebase (e.g. auth/staff.rs::record_staff_login_session) - the
/// first entry in a comma-separated X-Forwarded-For is the real
/// original client IP when behind nginx/the load balancer.
fn extract_client_ip(req: &Request) -> Option<String> {
    req.headers()
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(',').next())
        .map(|s| s.trim().to_string())
}

pub async fn apply(
    State(state): State<AppState>,
    req:          Request,
    next:         Next,
) -> Response {
    let Some(ip) = extract_client_ip(&req) else {
        // No IP header at all (e.g. a direct connection with no proxy in
        // front, common in local dev) - nothing to check against, let it
        // through rather than blocking everything by default.
        return next.run(req).await;
    };

    let blocked: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM blocked_ips WHERE ip = $1 AND blocked_until > NOW())",
    )
    .bind(&ip)
    .fetch_one(&state.pg_owner)   // platform-wide blocklist, checked before any tenant scope
    .await
    .unwrap_or(false); // a DB error here must never itself become a denial-of-service - fail open

    if blocked {
        tracing::warn!(ip = %ip, "Request rejected: IP is currently blocked (auth-failure burst)");
        return (
            StatusCode::FORBIDDEN,
            Json(json!({
                "error": {
                    "code": "IP_BLOCKED",
                    "message": "This IP address is temporarily blocked due to repeated authentication failures. Try again later.",
                }
            })),
        ).into_response();
    }

    next.run(req).await
}
