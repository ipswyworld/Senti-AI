// backend/src/middleware/rls_context.rs
// Axum middleware — extracts tenant_id + user_id from JWT claims
// and injects them into request extensions for downstream handlers

use axum::{
    extract::Request,
    middleware::Next,
    response::{IntoResponse, Json, Response},
    http::StatusCode,
};
use serde_json::json;

#[derive(Clone, Debug)]
pub struct RlsContext {
    pub tenant_id: String,
    pub user_id:   String,
    pub role:      String,
}

/// Middleware that extracts JWT claims and stores RlsContext in request extensions.
/// Every downstream handler that needs DB access reads from extensions via the
/// `rls_ctx` helper below, which returns a `Result` instead of panicking:
///   let ctx = rls_ctx(&req)?;
pub async fn rls_context_middleware(
    mut req: Request,
    next:    Next,
) -> Response {
    // JWT claims are already verified by the auth middleware upstream.
    // Here we just extract and package them for the RLS layer.
    let tenant_id = req
        .headers()
        .get("X-Tenant-ID")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();

    let user_id = req
        .headers()
        .get("X-User-ID")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();

    let role = req
        .headers()
        .get("X-User-Role")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("user")
        .to_string();

    // Public endpoints (health, auth/login) are allowed without context
    let path = req.uri().path();
    let is_public = matches!(
        path,
        "/health"
        | "/api/v2/auth/login"
        | "/api/v2/auth/register"
        | "/api/v2/auth/refresh"
        | "/erp/webhook/"
        | "/api/v2/mpesa/callback"
        | "/api/v2/admin/nodes"
        | "/api/v2/admin/dispatch"
    ) || path.starts_with("/erp/webhook/")
      || path.starts_with("/api/v2/mpesa/")
      || path.starts_with("/internal/agent/");

    if !is_public && (tenant_id.is_empty() || user_id.is_empty()) {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({
                "error":   "missing_context",
                "message": "Request is missing tenant or user context",
            })),
        ).into_response();
    }

    req.extensions_mut().insert(RlsContext { tenant_id, user_id, role });
    next.run(req).await
}

/// Helper used in every handler that needs a DB connection with RLS.
/// Example:
///   let ctx  = rls_ctx(&req)?;
///   let mut raw = pool.acquire().await?;
///   let mut conn = rls_conn(&mut raw, &ctx.tenant_id, &ctx.user_id).await?;
pub fn rls_ctx(req: &Request) -> Result<&RlsContext, Response> {
    req.extensions()
        .get::<RlsContext>()
        .ok_or_else(|| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error": "rls_context_missing"})),
            ).into_response()
        })
}
