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
use std::net::IpAddr;
use crate::AppState;

/// The address middleware/client_ip.rs resolved, unless it is a private one: that is our own proxy (or a developer's
/// machine) with TRUSTED_PROXY_HOPS not set, and blocking it would lock out everybody behind it.
fn extract_client_ip(req: &Request) -> Option<String> {
    let ip: IpAddr = req.headers().get("x-forwarded-for")?.to_str().ok()?.parse().ok()?;
    let private = match ip {
        IpAddr::V4(v4) => v4.is_private() || v4.is_loopback(),
        IpAddr::V6(v6) => v6.is_loopback() || (v6.segments()[0] & 0xfe00) == 0xfc00,
    };
    (!private).then(|| ip.to_string())
}

pub async fn apply(
    State(state): State<AppState>,
    req:          Request,
    next:         Next,
) -> Response {
    let Some(ip) = extract_client_ip(&req) else {
        // No public address to check: let it through rather than blocking everything by default.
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
