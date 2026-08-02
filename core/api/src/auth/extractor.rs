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
use crate::auth::jwt;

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

        // 1. Try to extract API Key
        let api_key = if let Some(key) = parts.headers.get("X-Senti-Key").and_then(|v| v.to_str().ok()) {
            Some(key.to_string())
        } else if let Some(auth_header) = parts.headers.get("Authorization").and_then(|v| v.to_str().ok()) {
            if let Some(token) = jwt::extract_from_header(auth_header) {
                if token.starts_with("sk_live_") || token.starts_with("sk_test_") {
                    Some(token.to_string())
                } else {
                    None
                }
            } else {
                None
            }
        } else {
            None
        };

        if let Some(key) = api_key {
            // Validate API Key
            let (user_hash, tenant_id, tier_str, key_id, rpm, rpd) = crate::api::handlers::developer::validate_api_key(
                &key,
                &state.pg,
                &state.redis,
            ).await
            .ok_or_else(|| AppError::Auth("Invalid or expired API key".to_string()))?;

            // Real gap closed (task #324): rate_limit_rpm/rpd were stored
            // per-key at creation but never enforced anywhere until now.
            crate::api::handlers::developer::enforce_api_key_rate_limit(
                key_id, rpm, rpd, &state.redis,
            ).await?;

            let tier = match tier_str.as_str() {
                "personal"      => UserTier::Personal,
                "business"      => UserTier::Business,
                "institutional" => UserTier::Institutional,
                other => return Err(AppError::Auth(
                    format!("Unknown tier in API key: {}", other)
                )),
            };

            let mode = match tier {
                UserTier::Personal => OperatingMode::Personal,
                UserTier::Business => OperatingMode::Business,
                UserTier::Institutional => OperatingMode::Institutional,
            };

            let claims = jwt::Claims {
                sub: user_hash.clone(),
                tier: tier_str.clone(),
                mode: tier_str.clone(),
                tenant_id: tenant_id.clone(),
                exp: senti_chronos::Chronos.utc_now().timestamp() + 3600,
                iat: senti_chronos::Chronos.utc_now().timestamp(),
                jti: "".to_string(),
                role: None,
                branch_id: None,
            };

            return Ok(AuthUser {
                user_hash,
                tier,
                mode,
                tenant_id,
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

