// backend/src/api/middleware/rate_limit.rs
// OWASP ASVS V13.4 — rate limiting per IP and path (per-user limits: rate_limit_middleware.rs)

use axum::{
    extract::Request,
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Json, Response},
};
use serde_json::json;
use std::sync::Arc;
use tokio::sync::Mutex;
use std::collections::HashMap;
use std::time::{Duration, Instant};
use tracing::warn;

#[derive(Clone)]
pub struct RateLimiter {
    // (key, window_start, count)
    buckets: Arc<Mutex<HashMap<String, (Instant, u32)>>>,
}

impl RateLimiter {
    pub fn new() -> Self {
        Self { buckets: Arc::new(Mutex::new(HashMap::new())) }
    }

    pub async fn check(&self, key: &str, limit: u32, window: Duration) -> bool {
        let mut buckets = self.buckets.lock().await;
        let now = Instant::now();
        // Every address and path leaves an entry: drop the finished ones before the map grows without bound.
        if buckets.len() > 10_000 {
            buckets.retain(|_, (start, _)| now.duration_since(*start) <= window);
        }
        let entry = buckets.entry(key.to_string()).or_insert((now, 0));

        if now.duration_since(entry.0) > window {
            *entry = (now, 1);
            true
        } else if entry.1 < limit {
            entry.1 += 1;
            true
        } else {
            false
        }
    }
}

pub async fn rate_limit_middleware(
    req: Request,
    next: Next,
) -> Response {
    let path = req.uri().path().to_string();

    // Determine limit by endpoint sensitivity
    let (limit, window_secs): (u32, u64) = if path.contains("/auth/") {
        (10, 60)       // Auth: 10 req/min
    } else if path.contains("/payroll/") || path.contains("/gl/") {
        (30, 60)       // Financial: 30 req/min
    } else if path.contains("/pos/sale") {
        (120, 60)      // POS: 120/min (high-volume)
    } else {
        (200, 60)      // Default: 200 req/min
    };

    // The address middleware/client_ip.rs resolved. A tenant header used to win here, so a caller could pick its bucket.
    let key = req.headers()
        .get("X-Forwarded-For")
        .and_then(|v| v.to_str().ok())
        .map_or_else(|| "ip:unknown".to_string(), |ip| format!("ip:{ip}"));
    let limit = limit.saturating_mul(crate::auth::rate_limit::multiplier());

    // Note: In production use Redis-backed sliding window via senti-control-plane's Redis client
    // This in-memory check is the fast-path fallback
    let limiter = req.extensions().get::<Arc<RateLimiter>>().cloned();
    if let Some(lim) = limiter {
        if !lim.check(&format!("{}:{}", key, path), limit, Duration::from_secs(window_secs)).await {
            warn!(key=%key, path=%path, limit=%limit, "Rate limit exceeded");
            return (
                StatusCode::TOO_MANY_REQUESTS,
                Json(json!({
                    "error":   "rate_limit_exceeded",
                    "message": "Too many requests. Please slow down.",
                    "limit":   limit,
                    "window":  window_secs,
                })),
            ).into_response();
        }
    }

    next.run(req).await
}
