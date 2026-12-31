use axum::{
    async_trait,
    extract::FromRequestParts,
    http::request::Parts,
};
use senti_core::self_model::{
    meta_state::UserTier,
    operating_mode::OperatingMode,
};
use crate::{AppState, error::AppError};
use crate::auth::{api_key::ApiKeyCaller, jwt};

/// Injected into protected route handlers.
/// Extracting this automatically validates the JWT.
#[derive(Debug, Clone)]
pub struct AuthUser {
    pub user_hash:  String,
    pub tier:       UserTier,
    pub mode:       OperatingMode,
    pub tenant_id:  Option<String>,
    pub claims:     jwt::Claims,
}

impl AuthUser {
    pub fn user_hash(&self) -> &str { &self.user_hash }
    pub fn is_personal(&self)      -> bool { self.tier == UserTier::Personal }
    pub fn is_business(&self)      -> bool { self.tier == UserTier::Business }
    pub fn is_institutional(&self) -> bool { self.tier == UserTier::Institutional }
}

#[async_trait]
impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        use crate::auth::session_auth;

        // 1. An API key, already checked by rls_context_middleware (auth/api_key.rs).
        if let Some(ApiKeyCaller(claims)) = parts.extensions.get::<ApiKeyCaller>().cloned() {
            let (tier, mode) = match claims.tier.as_str() {
                "personal"      => (UserTier::Personal, OperatingMode::Personal),
                "business"      => (UserTier::Business, OperatingMode::Business),
                "institutional" => (UserTier::Institutional, OperatingMode::Institutional),
                other => return Err(AppError::Auth(format!("Unknown tier in API key: {other}"))),
            };
            return Ok(AuthUser {
                user_hash: claims.sub.clone(),
                tier,
                mode,
                tenant_id: claims.tenant_id.clone(),
                claims,
            });
        }

        // 2. Fall back to standard JWT Auth
        let auth_header = parts.headers
            .get("Authorization")
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| AppError::Auth(
                "Missing authentication credentials. Use X-Senti-Key header or Authorization Bearer token.".to_string()
            ))?;

        let token = jwt::extract_from_header(auth_header)
            .ok_or_else(|| AppError::Auth(
                "Invalid Authorization format. Use: Bearer <token>".to_string()
            ))?;

        let claims = jwt::verify(token, &state.config.jwt_secret)?;

        // Check token-level revocation (jti blocklist)
        if session_auth::is_revoked(&claims.jti, &state.redis).await {
            return Err(AppError::Auth("Token has been revoked. Please login again.".to_string()));
        }

        // Check user-level revocation (account disabled)
        if session_auth::is_user_globally_revoked(
            &claims.sub, claims.iat, &state.redis
        ).await {
            return Err(AppError::Auth("Account access has been revoked.".to_string()));
        }

        let tier = match claims.tier.as_str() {
            "personal"      => UserTier::Personal,
            "business"      => UserTier::Business,
            "institutional" => UserTier::Institutional,
            other => return Err(AppError::Auth(
                format!("Unknown tier in token: {}", other)
            )),
        };

        let mode = match claims.mode.as_str() {
            "personal"      => OperatingMode::Personal,
            "business"      => OperatingMode::Business,
            "institutional" => OperatingMode::Institutional,
            _               => OperatingMode::Personal,
        };

        Ok(AuthUser {
            user_hash: claims.sub.clone(),
            tier,
            mode,
            tenant_id: claims.tenant_id.clone(),
            claims,
        })
    }
}

/// Optional auth: doesn't fail if no JWT, returns None.
/// Used for public endpoints that can optionally personalize.
pub struct OptionalAuthUser(pub Option<AuthUser>);

#[async_trait]
impl FromRequestParts<AppState> for OptionalAuthUser {
    type Rejection = std::convert::Infallible;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        Ok(OptionalAuthUser(
            AuthUser::from_request_parts(parts, state).await.ok()
        ))
    }
}

/// Real bug fix: this used to delegate to `AuthUser::from_request_parts`,
/// which builds a `UserTier` and rejects any token whose `tier` claim
/// isn't personal/business/institutional - including "staff". Dozens of
/// handlers across the codebase (work_inbox.rs, review_queue.rs,
/// service_accounts.rs, watchlist.rs, and more) take a plain
/// `claims: Claims` / `_claims: Claims` parameter purely as an
/// "is this caller authenticated at all" gate, relying on
/// `require_staff_middleware` (layered separately on `/api/v2/admin/*`)
/// for the actual staff-only enforcement - they were never meant to
/// reject staff tokens themselves. Because every one of them still
/// re-runs this extractor regardless of what middleware already
/// verified, every staff-tier request to any of them 401'd, which the
/// Control Centre's own fetch interceptor treats as "session expired"
/// and bounces straight back to /login - undoing a login that had just
/// succeeded. Fixed by verifying the JWT directly here, with no tier
/// allowlist: any well-formed, unexpired, correctly-signed token
/// produces valid `Claims` regardless of tier. Handlers that actually
/// need tier-specific behavior already branch on `claims.tier`
/// themselves (see work_inbox.rs's own `verify_staff_claims`).
#[async_trait]
impl FromRequestParts<AppState> for jwt::Claims {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        use crate::auth::session_auth;

        if let Some(ApiKeyCaller(claims)) = parts.extensions.get::<ApiKeyCaller>() {
            return Ok(claims.clone());
        }

        let auth_header = parts.headers
            .get("Authorization")
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| AppError::Auth(
                "Missing authentication credentials. Use Authorization Bearer token.".to_string()
            ))?;

        let token = jwt::extract_from_header(auth_header)
            .ok_or_else(|| AppError::Auth(
                "Invalid Authorization format. Use: Bearer <token>".to_string()
            ))?;

        let claims = jwt::verify(token, &state.config.jwt_secret)?;

        if session_auth::is_revoked(&claims.jti, &state.redis).await {
            return Err(AppError::Auth("Token has been revoked. Please login again.".to_string()));
        }
        if session_auth::is_user_globally_revoked(
            &claims.sub, claims.iat, &state.redis
        ).await {
            return Err(AppError::Auth("Account access has been revoked.".to_string()));
        }

        Ok(claims)
    }
}

