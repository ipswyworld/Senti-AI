// backend/src/middleware/rls_context.rs
// Axum middleware — extracts tenant_id + user_id from JWT claims
// and injects them into request extensions for downstream handlers

use axum::{
    extract::{Request, State},
    middleware::Next,
    response::{IntoResponse, Json, Response},
    http::StatusCode,
};
use serde_json::json;
use crate::AppState;
use crate::auth::{api_key, jwt};

#[derive(Clone, Debug)]
pub struct RlsContext {
    pub tenant_id: String,
    pub user_id:   String,
    pub role:      String,
    /// Real gap closed (task #211): branch-scoped RBAC. `None` means
    /// "unscoped" - this caller sees every branch (staff with no branch
    /// assignment, or any non-staff tier, which never carries a branch
    /// at all). `Some(branch_id)` means handlers that support branch
    /// scoping (e.g. admin::branch_rollup) should filter to just that
    /// branch. Derived from claims.branch_id the exact same way
    /// tenant_id/user_id/role already are below - same code shape,
    /// deliberately not a parallel mechanism.
    pub branch_id: Option<String>,
}

/// Middleware that extracts JWT claims and stores RlsContext in request extensions.
/// Every downstream handler that needs DB access reads from extensions via the
/// `rls_ctx` helper below, which returns a `Result` instead of panicking:
///   let ctx = rls_ctx(&req)?;
///
/// Real fix (found while verifying the apps/web/personal frontend rebuild
/// end-to-end, task: get login actually working): this previously read
/// X-Tenant-ID/X-User-ID/X-User-Role *headers*, on the assumption an
/// upstream gateway had already verified the JWT and forwarded its claims
/// as headers - no such gateway exists in this deployment (core/api IS
/// the edge for direct browser/SDK clients), so those headers were never
/// set by any real caller and every non-public authenticated request
/// 401'd with "missing_context" before ever reaching its handler. This
/// now verifies the JWT itself (the exact same jwt::verify + Authorization
/// header path AuthUser's extractor uses in auth/extractor.rs, kept in
/// sync deliberately) and derives real tenant_id/user_id from the claims.
///
/// Personal-tier users have no tenant (claims.tenant_id is None by
/// design - see auth::extractor::AuthUser) and must not be rejected for
/// that: their scope is `Claims::tenant_key()`, a key of their own, so RlsContext.tenant_id is never empty for a real user.
pub async fn rls_context_middleware(
    State(state): State<AppState>,
    mut req: Request,
    next:    Next,
) -> Response {
    // Public endpoints (health, auth/login) are allowed without context
    let path = req.uri().path();
    let is_public = matches!(
        path,
        "/health"
        | "/api/v2/auth/login"
        | "/api/v2/auth/register"
        | "/api/v2/auth/refresh"
        // Real pre-existing gap closed alongside #237/#251 (Layer 0
        // multi-workspace identity): business_register/business_login
        // were already real handlers (see auth.rs) but were never added
        // here, so every call would 401 with "missing_context" at this
        // middleware before ever reaching the handler — there's no JWT
        // yet on a register/login call. institutional/{register,login}
        // are new in this same change and need the same treatment.
        | "/api/v2/auth/business/register"
        | "/api/v2/auth/business/login"
        | "/api/v2/auth/institutional/register"
        | "/api/v2/auth/institutional/login"
        | "/erp/webhook/"
        | "/api/v2/mpesa/callback"
        // Real staff/admin auth (Senti Control Centre) - added alongside
        // building these endpoints (auth/staff.rs). staff_login has no
        // token yet by definition; create_staff_account does its own
        // real authorization inline (bootstrap-only-when-empty, then
        // superadmin-only) rather than depending on this middleware.
        | "/api/v2/auth/staff/login"
        | "/api/v2/auth/staff/register"
        // Real bug fix: analytics::track takes Option<AuthUser> and is
        // deliberately meant to work for anonymous callers too (its own
        // header comment: "analytics must never block or fail the
        // caller's real action") - PageViewTracker in every frontend's
        // App.tsx fires this unconditionally on mount, including on the
        // public /login page before any token exists. This middleware's
        // allowlist didn't include it, so every pre-login page_view call
        // 401'd, which every frontend's api.ts interceptor treats as
        // "session expired" -> logout() -> window.location.href='/login'
        // -> full reload -> PageViewTracker fires again -> 401 again,
        // an infinite reload loop that made login itself unreachable.
        | "/api/v2/analytics/track"
        // A-60: callers that cannot hold a Senti JWT. Each handler authenticates the caller itself; this list only
        // stops the middleware from demanding a JWT first (which made every one of them unreachable, or reachable
        // only by an already-signed-in user, which was the worse case for the two takeovers fixed alongside).
        //   sign-in ceremonies: WebAuthn challenge/response, OIDC state + provider token exchange
        | "/api/v2/auth/passkey/auth/start"
        | "/api/v2/auth/passkey/auth/complete"
        | "/api/v2/auth/staff/passkey/login/start"
        | "/api/v2/auth/staff/passkey/login/complete"
        | "/api/v2/auth/oidc/start"
        | "/api/v2/auth/oidc/callback"
        //   passkey sign-up: new numbers only; an existing account needs its owner's JWT (require_passkey_owner)
        | "/api/v2/auth/passkey/register/start"
        | "/api/v2/auth/passkey/register/complete"
        //   Telegram: Telegram's own login signature (require_telegram_signature, fails closed)
        | "/api/v2/auth/telegram/register"
        | "/api/v2/auth/telegram/login"
        //   webhooks: WhatsApp verify token; Slack v0 request signature; Teams: Microsoft Bot Framework token
        //   (auth/bot_framework.rs) - all fail closed
        | "/api/v2/webhook/whatsapp"
        | "/api/v2/integrations/slack/webhook"
        | "/api/v2/integrations/teams/webhook"
        //   WebSocket upgrades: browsers cannot send an Authorization header; each handler verifies ?token=
        | "/api/v2/ws"
        | "/api/v2/ws/user"
        | "/api/v2/ws/staff"
        | "/api/v2/ws/collaboration"
        //   public price list (read-only catalog)
        | "/api/v2/pricing"
        //   Prometheus scrape: its own bearer token, METRICS_SCRAPE_TOKEN (health.rs metrics_handler, fails closed)
        | "/metrics"
    ) || path.starts_with("/erp/webhook/")
      || path.starts_with("/api/v2/mpesa/")
      || path.starts_with("/internal/agent/")
      || path.starts_with("/api/v2/ws/markets/")          // ?token= verified in market_ws_handler
      // Service-to-service: the ServiceAccount extractor (X-Service-Account-Key, hashed, revocable) authenticates,
      // and /internal/* also passes the mTLS check. Before this, a service with only its key got 401 here, so the
      // business engine could never post to the ledger and the W21 internal agent route was unreachable.
      || path.starts_with("/internal/ledger/")
      || path.starts_with("/internal/features/")    // A-60: ServiceAccount + `features:read` (data_platform.rs)
      || path.starts_with("/internal/v2/agents/");

    // A developer API key instead of a sign-in token (A-68). Public paths authenticate in their own handler.
    let key_caller = match api_key::from_headers(req.headers()) {
        Some(key) if !is_public => {
            match api_key::authenticate(&state, key, req.headers(), req.method(), path).await {
                Ok(claims) => Some(claims),
                Err(refused) => return refused,
            }
        }
        _ => None,
    };
    if let Some(claims) = &key_caller {
        req.extensions_mut().insert(api_key::ApiKeyCaller(claims.clone()));
    }

    let claims = key_caller.or_else(|| req
        .headers()
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(jwt::extract_from_header)
        .and_then(|token| jwt::verify(token, &state.config.jwt_secret).ok()));

    let (tenant_id, user_id, role, branch_id) = match claims {
        Some(c) => (
            c.tenant_key(),
            c.sub,
            c.tier,
            c.branch_id,
        ),
        None => (String::new(), String::new(), "user".to_string(), None),
    };

    if !is_public && user_id.is_empty() {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({
                "error":   "missing_context",
                "message": "Request is missing tenant or user context",
            })),
        ).into_response();
    }

    // P0-A stage 2: the request's caller, read by the tenant-stamping pool (db::rls::tenant_stamping) whenever this
    // request checks out a connection. Has no effect on the owner pool.
    let scope = crate::db::rls::TenantScope {
        tenant_id: if tenant_id == "personal" { String::new() } else { tenant_id.clone() },
        user_id: user_id.clone(),
        role: role.clone(),
    };
    req.extensions_mut().insert(RlsContext { tenant_id, user_id, role, branch_id });
    crate::db::rls::REQUEST_TENANT.scope(scope, next.run(req)).await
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
