// core/api/src/middleware/require_staff.rs
//
// The second half of the real gap closed alongside auth/staff.rs: even
// once staff/admin login exists, nothing server-side ever checked that
// a caller hitting /api/v2/admin/* actually had a staff-tier token.
// rls_context_middleware verifies *a* valid JWT exists (any tier), but
// deliberately doesn't gate by tier - it's a request-context extractor,
// not an authorization boundary. This middleware IS that boundary:
// every /api/v2/admin/* path (with the same two exceptions
// rls_context_middleware already carves out as public: node heartbeat
// ingestion and dispatch, which authenticate via a different mechanism)
// now requires claims.tier == "staff".
//
// Implemented as a path-prefix check inside one middleware function
// (same pattern rls_context_middleware itself already uses) rather than
// restructuring all 73 `/api/v2/admin/*` route registrations into a
// separate nested router - lower risk of silently missing one while
// moving them.

use axum::{
    extract::{Request, State},
    middleware::Next,
    response::{IntoResponse, Json, Response},
    http::StatusCode,
};
use serde_json::json;
use crate::AppState;
use crate::auth::jwt;


pub async fn require_staff_middleware(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Response {
    let path = req.uri().path().to_string();

    // /api/v2/admin/* plus the operator routes listed in staff_routes.rs (method + exact pattern, so
    // customer-facing neighbours such as data-sharing consent stay open).
    if !crate::middleware::staff_routes::is_staff_only(req.method().as_str(), &path) {
        return next.run(req).await;
    }

    let claims = req
        .headers()
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(jwt::extract_from_header)
        .and_then(|token| jwt::verify(token, &state.config.jwt_secret).ok());

    match claims {
        Some(c) if c.tier == "staff" => next.run(req).await,
        Some(_) => {
            tracing::warn!(path = %path, "Rejected an operator-only request from a non-staff-tier token");
            (
                StatusCode::FORBIDDEN,
                Json(json!({ "error": "staff_role_required", "message": "This endpoint requires a staff account." })),
            ).into_response()
        }
        None => (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "missing_token" })),
        ).into_response(),
    }
}
