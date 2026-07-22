use axum::{
    extract::{Request, State},
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use crate::AppState;
use crate::auth::rate_limit;

pub async fn apply(
    State(state): State<AppState>,
    req:          Request,
    next:         Next,
) -> Response {
    // Extract user identity from extensions (set by JWT middleware if present)
    // For unauth requests (auth endpoints), skip rate limiting
    let (user_hash, tier) = match req.extensions().get::<crate::auth::extractor::AuthUser>() {
        Some(user) => (user.user_hash.clone(), user.claims.tier.clone()),
        None       => {
            // Unauthenticated — apply strict global limit
            ("anonymous".to_string(), "personal".to_string())
        }
    };

    // Real gap closed (task #211): branch-aware rate limiting. RlsContext
    // is inserted into request extensions by
    // middleware::rls_context::rls_context_middleware, which — per
    // routes.rs's layer ordering — always runs before this middleware
    // (rate_limit_middleware::apply is layered on the inner `protected`
    // router, rls_context_middleware wraps the merged router outside
    // it), so it's already populated by the time we get here.
    // branch_id is None for every caller without a branch assignment
    // (the overwhelming majority — see jwt.rs's Claims.branch_id doc),
    // in which case check_scoped behaves identically to the old
    // `check`.
    let branch_id = req.extensions()
        .get::<crate::middleware::rls_context::RlsContext>()
        .and_then(|ctx| ctx.branch_id.clone());

    let result = rate_limit::check_scoped(&user_hash, &tier, branch_id.as_deref(), &state.redis).await;

    match result {
        rate_limit::RateLimitResult::Allowed { remaining } => {
            let mut response = next.run(req).await;
            // A plain integer's Display output is always valid header-value
            // ASCII, but guard against a future change to `remaining`'s type
            // by falling back to a safe static value instead of panicking.
            match remaining.to_string().parse() {
                Ok(header_value) => {
                    response.headers_mut().insert("X-RateLimit-Remaining", header_value);
                }
                Err(e) => {
                    tracing::warn!("Failed to encode X-RateLimit-Remaining header: {}", e);
                }
            }
            response
        }
        rate_limit::RateLimitResult::Exceeded { limit, retry_after_secs } => {
            tracing::warn!("Rate limit exceeded: {}... ({})", &user_hash[..8usize.min(user_hash.len())], tier);
            (
                StatusCode::TOO_MANY_REQUESTS,
                [
                    ("X-RateLimit-Limit", limit.to_string()),
                    ("Retry-After", retry_after_secs.to_string()),
                ],
                Json(json!({
                    "error": {
                        "code": "RATE_LIMIT_EXCEEDED",
                        "message": format!(
                            "Too many requests. Limit: {} per minute. \
                             Retry after {} seconds.",
                            limit, retry_after_secs
                        )
                    }
                })),
            ).into_response()
        }
    }
}