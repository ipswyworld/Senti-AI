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
use crate::middleware::rls_context::RlsContext;

/// Whose allowance a request counts against: (user, tier). rls_context_middleware runs first and stores the caller
/// from the verified token. This used to look for an `AuthUser` extension, which nothing ever inserts (it is an
/// extractor), so every signed-in user shared one "anonymous" bucket of 30 requests a minute.
fn caller(ctx: Option<&RlsContext>) -> (String, String) {
    match ctx {
        Some(c) if !c.user_id.is_empty() => (c.user_id.clone(), c.role.clone()),
        _ => ("anonymous".to_string(), "personal".to_string()),
    }
}

pub async fn apply(
    State(state): State<AppState>,
    req:          Request,
    next:         Next,
) -> Response {
    let (user_hash, tier) = caller(req.extensions().get::<RlsContext>());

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
        .get::<RlsContext>()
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

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx(user: &str, tier: &str) -> RlsContext {
        RlsContext { tenant_id: "t-1".into(), user_id: user.into(), role: tier.into(), branch_id: None }
    }

    #[test]
    fn each_signed_in_user_has_their_own_allowance_at_their_own_tier() {
        let (a, b) = (ctx("user-a", "business"), ctx("user-b", "business"));
        assert_eq!(caller(Some(&a)), ("user-a".to_string(), "business".to_string()));
        assert_ne!(caller(Some(&a)), caller(Some(&b)));
    }

    #[test]
    fn callers_without_a_verified_token_share_the_strict_allowance() {
        let anonymous = ("anonymous".to_string(), "personal".to_string());
        assert_eq!(caller(None), anonymous);
        assert_eq!(caller(Some(&ctx("", "user"))), anonymous);
    }
}
