// core/api/src/middleware/require_workspace_role.rs
//
// A-45 owner RBAC: enforces workspace_roles.rs. For a route that names a minimum role, the caller's role in the
// workspace their token is scoped to is read from tenant_members (not the token, so a demotion or removal takes
// effect on the next request) and the request is refused with 403 if it is too low.
//
// Staff tokens pass (Control Centre operators act across workspaces; staff routes are gated separately). Personal
// tokens pass through to the handler, which already refuses business routes without a workspace. A request with no
// valid token is left to rls_context_middleware, which answers 401.

use axum::{
    extract::{Request, State},
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Json, Response},
};
use serde_json::json;

use crate::auth::jwt;
use crate::middleware::workspace_roles;
use crate::AppState;

/// The caller's role in the current workspace, for handlers that need finer checks (granting roles, removing
/// members). Only present on requests that matched a rule.
#[derive(Debug, Clone)]
pub struct WorkspaceRole(pub String);

/// The caller's current role in `tenant_id`, or None if they are not a member.
pub async fn member_role(pg: &sqlx::PgPool, user_hash: &str, tenant_id: &str) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar::<_, String>("SELECT role FROM tenant_members WHERE user_hash = $1 AND tenant_id = $2")
        .bind(user_hash)
        .bind(tenant_id)
        .fetch_optional(pg)
        .await
}

pub async fn require_workspace_role_middleware(State(state): State<AppState>, mut req: Request, next: Next) -> Response {
    let Some(required) = workspace_roles::required_role(req.method().as_str(), req.uri().path()) else {
        return next.run(req).await;
    };
    let claims = req
        .headers()
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(jwt::extract_from_header)
        .and_then(|token| jwt::verify(token, &state.config.jwt_secret).ok());
    let Some(claims) = claims else { return next.run(req).await };
    if claims.tier == "staff" {
        return next.run(req).await;
    }
    let Some(tenant_id) = claims.tenant_id.as_deref() else { return next.run(req).await };

    // Owner pool: this layer runs outside the request's RLS tenant scope, and the lookup is already bound to the
    // verified token's own user and tenant.
    match member_role(&state.pg_owner, &claims.sub, tenant_id).await {
        Ok(Some(role)) if workspace_roles::allows(&role, required) => {
            req.extensions_mut().insert(WorkspaceRole(role));
            next.run(req).await
        }
        Ok(Some(role)) => {
            tracing::info!(path = %req.uri().path(), %role, required, "workspace role too low");
            (
                StatusCode::FORBIDDEN,
                Json(json!({
                    "error": "workspace_role_required",
                    "message": format!("This needs the {required} role or higher in this workspace; you are {role}."),
                    "required_role": required,
                    "your_role": role,
                })),
            )
                .into_response()
        }
        Ok(None) => (
            StatusCode::FORBIDDEN,
            Json(json!({ "error": "not_a_member", "message": "You are no longer a member of this workspace." })),
        )
            .into_response(),
        Err(e) => {
            tracing::error!(error = %e, "workspace role lookup failed");
            (StatusCode::SERVICE_UNAVAILABLE, Json(json!({ "error": "role_lookup_failed" }))).into_response()
        }
    }
}
