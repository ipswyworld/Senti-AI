use axum::{Json, extract::State};
use serde::{Deserialize, Serialize};
use crate::{AppState, error::AppError};
use crate::auth::{jwt, extractor::AuthUser};
use crate::security::hashing;
use sqlx::Row;
use crate::auth::{passkeys, step_up, oidc};

// ── REQUEST / RESPONSE TYPES ────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct PersonalRegisterRequest {
    pub phone: String,
    pub name:  Option<String>,
    #[serde(flatten)]
    pub proof: crate::trust::SignupProof,
}

#[derive(Debug, Deserialize)]
pub struct PersonalLoginRequest {
    pub phone: String,
}

#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub token:      String,
    pub user_hash:  String,
    pub tier:       String,
    pub expires_in: i64,
}

#[derive(Debug, Deserialize)]
pub struct BusinessRegisterRequest {
    pub org_name: String,
    pub name:     String,
    pub email:    String,
    /// ISO 3166-1 alpha-2 country the business is registering from —
    /// drives `tenants.data_residency_region` via
    /// `senti_geography_truth::lookup()`. Optional so existing callers
    /// that don't send it keep working (defaults to Kenya, this
    /// platform's home jurisdiction).
    pub country_code: Option<String>,
    #[serde(flatten)]
    pub proof: crate::trust::SignupProof,
}

#[derive(Debug, Deserialize)]
pub struct PasskeyRegisterStartRequest {
    pub phone: String,
    pub name:  Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct PasskeyRegisterCompleteRequest {
    pub phone:    String,
    pub name:     Option<String>,
    pub reg_data: serde_json::Value,  // WebAuthn credential JSON from browser
}

#[derive(Debug, Deserialize)]
pub struct PasskeyAuthStartRequest {
    pub phone: String,
}

#[derive(Debug, Deserialize)]
pub struct PasskeyAuthCompleteRequest {
    pub phone:     String,
    pub auth_data: serde_json::Value,  // WebAuthn assertion from browser
}

// ── PERSONAL REGISTRATION (Phase 5: no OTP — beta mode) ────

pub async fn personal_register(
    State(state): State<AppState>,
    headers:      axum::http::HeaderMap,
    Json(req):    Json<PersonalRegisterRequest>,
) -> Result<Json<AuthResponse>, AppError> {
    let user_hash = hashing::hash_phone(&req.phone, &state.config.jwt_secret);

    // Check if already registered
    let existing = sqlx::query("SELECT user_hash FROM users WHERE user_hash = $1")
        .bind(&user_hash)
        .fetch_optional(&state.pg)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    if existing.is_none() {
        let screen = crate::trust::screen_signup(&state.pg_owner, &headers, None, &req.proof).await?;
        // Create new user
        sqlx::query(
            "INSERT INTO users (user_hash, tier, name_display) \
             VALUES ($1, 'personal', $2)"
        )
        .bind(&user_hash)
        .bind(req.name.as_deref().unwrap_or(""))
        .execute(&state.pg)
        .await
        .map_err(|e| AppError::Internal(format!("Registration failed: {}", e)))?;

        crate::trust::record_signup(&state.pg_owner, &user_hash, screen).await;
        tracing::info!("New personal user registered: {}...", &user_hash[..8]);
    }

    // Issue JWT
    let claims  = jwt::Claims::new_personal(&user_hash);
    let expires = claims.expires_in_secs();
    let token   = jwt::sign(&claims, &state.config.jwt_secret)?;

    // Update last login
    let _ = sqlx::query(
        "UPDATE users SET last_login_at = NOW(), login_count = login_count + 1 \
         WHERE user_hash = $1"
    )
    .bind(&user_hash)
    .execute(&state.pg)
    .await;

    Ok(Json(AuthResponse {
        token,
        user_hash: format!("{}...", &user_hash[..8]),  // Never return full hash
        tier:      "personal".to_string(),
        expires_in:expires,
    }))
}

// ── PERSONAL LOGIN ──────────────────────────────────────────

pub async fn personal_login(
    State(state): State<AppState>,
    headers:      axum::http::HeaderMap,
    Json(req):    Json<PersonalLoginRequest>,
) -> Result<Json<AuthResponse>, AppError> {
    let user_hash = hashing::hash_phone(&req.phone, &state.config.jwt_secret);
    let ip = crate::auth::velocity::extract_ip(&headers);

    // Bot/credential-stuffing defense (task #359): this endpoint has no
    // password/OTP check at all today (see the header comment below -
    // "Phase 5: no OTP - beta mode"), which makes velocity limiting the
    // one real control available against phone-number enumeration until
    // real credential verification is a deliberate product decision.
    // Checked BEFORE the lookup so an attacker gets rate-limited, not a
    // free "registered or not" oracle via timing/error differences.
    crate::auth::velocity::enforce_velocity(&state.pg, &user_hash, ip.as_deref()).await?;

    let row = sqlx::query("SELECT user_hash, is_active FROM users WHERE user_hash = $1")
        .bind(&user_hash)
        .fetch_optional(&state.pg)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let row = match row {
        Some(r) => r,
        None => {
            crate::auth::velocity::record_attempt(&state.pg, &user_hash, ip.as_deref(), "personal_login", false).await;
            return Err(AppError::Auth("Phone number not registered".to_string()));
        }
    };

    let is_active: bool = row.try_get("is_active")
        .map_err(|e| AppError::Internal(e.to_string()))?;

    if !is_active {
        crate::auth::velocity::record_attempt(&state.pg, &user_hash, ip.as_deref(), "personal_login", false).await;
        return Err(AppError::Auth("Account is disabled".to_string()));
    }

    crate::auth::velocity::record_attempt(&state.pg, &user_hash, ip.as_deref(), "personal_login", true).await;
    crate::trust::observe_login(&state.pg_owner, &user_hash, &headers).await;

    let claims  = jwt::Claims::new_personal(&user_hash);
    let expires = claims.expires_in_secs();
    let token   = jwt::sign(&claims, &state.config.jwt_secret)?;

    let _ = sqlx::query(
        "UPDATE users SET last_login_at = NOW(), login_count = login_count + 1 \
         WHERE user_hash = $1"
    )
    .bind(&user_hash)
    .execute(&state.pg)
    .await;

    // Real fix (Settings > Security section had nothing to show - this
    // real user_sessions table was already used by admin::list_sessions/
    // force_logout, but nothing on the personal-phone-login path ever
    // wrote a row into it, so every real personal user's own "active
    // sessions" list was structurally always empty). Real insert here,
    // scoped to this exact JWT via its jti so me::list_my_sessions can
    // mark "this device" correctly.
    record_login_session(&state, &user_hash, &claims.jti, expires, &headers).await;

    Ok(Json(AuthResponse {
        token,
        user_hash: format!("{}...", &user_hash[..8]),
        tier:      "personal".to_string(),
        expires_in:expires,
    }))
}

/// Best-effort session record - a failure here must never block login
/// itself (this is telemetry for the user's own Security view, not a
/// security control), hence the swallowed error + warn log rather than `?`.
async fn record_login_session(
    state:      &AppState,
    user_hash:  &str,
    jti:        &str,
    expires_in: i64,
    headers:    &axum::http::HeaderMap,
) {
    let user_agent = headers.get("user-agent").and_then(|v| v.to_str().ok());
    let ip = headers.get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(',').next())
        .map(|s| s.trim().to_string());

    let result = sqlx::query(
        "INSERT INTO user_sessions \
            (session_id, user_id, token_jti, expires_at, login_method, login_ip, login_user_agent, last_active_at) \
         VALUES (gen_random_uuid(), $1, $2, NOW() + ($3 || ' seconds')::interval, 'phone', $4::inet, $5, NOW())"
    )
    .bind(user_hash)
    .bind(jti)
    .bind(expires_in.to_string())
    .bind(ip)
    .bind(user_agent)
    .execute(&state.pg)
    .await;

    if let Err(e) = result {
        tracing::warn!("Could not record login session for user (non-fatal): {e}");
    }
}

// ── BUSINESS REGISTRATION ────────────────────────────────────

pub async fn business_register(
    State(state): State<AppState>,
    headers:      axum::http::HeaderMap,
    Json(req):    Json<BusinessRegisterRequest>,
) -> Result<Json<AuthResponse>, AppError> {
    let user_hash = hashing::hash_pii(&req.email, &state.config.jwt_secret);

    let screen = crate::trust::screen_signup(&state.pg_owner, &headers, Some(&req.email), &req.proof).await?;

    // Data residency (Track 3 completion pass): resolve the registering
    // business's country to its data_residency_region via the real
    // Geography Truth engine. An unrecognized/missing country code falls
    // back to Kenya's region rather than leaving the tenant untagged —
    // this platform's home jurisdiction is the sensible default, not an
    // arbitrary one.
    let country_code = req.country_code.as_deref().unwrap_or("KE");
    let data_residency_region = senti_geography_truth::lookup(country_code)
        .map(|p| p.data_residency_region.to_string())
        .unwrap_or_else(|| senti_geography_truth::lookup("KE")
            .map(|p| p.data_residency_region.to_string())
            .unwrap_or_else(|| "africa_east".to_string()));

    // Create tenant
    let tenant_row = sqlx::query(
        "INSERT INTO tenants (name, tier, product_name, data_residency_region) \
         VALUES ($1, 'business', 'Senti Business', $2) \
         RETURNING tenant_id"
    )
    .bind(&req.org_name)
    .bind(&data_residency_region)
    .fetch_one(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let tenant_id: String = tenant_row.try_get("tenant_id")
        .map_err(|e| AppError::Internal(e.to_string()))?;

    // Create user
    sqlx::query(
        "INSERT INTO users (user_hash, tier, name_display) \
         VALUES ($1, 'business', $2) \
         ON CONFLICT (user_hash) DO NOTHING"
    )
    .bind(&user_hash)
    .bind(&req.name)
    .execute(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    // Link user to tenant as admin
    sqlx::query(
        "INSERT INTO tenant_members (user_hash, tenant_id, role) \
         VALUES ($1, $2, 'org_admin') \
         ON CONFLICT DO NOTHING"
    )
    .bind(&user_hash)
    .bind(&tenant_id)
    .execute(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    crate::trust::record_signup(&state.pg_owner, &user_hash, screen).await;

    // Real Billing Engine gap closed (task #313/314): senti_subscriptions
    // previously had zero write path anywhere - every business tenant
    // had no subscription row at all. Non-fatal: a signup must never
    // fail because of a billing-plumbing error.
    if let Err(e) = crate::api::handlers::billing::create_trial_subscription(
        &state.pg, Some(&tenant_id), None, "business", "monthly",
    ).await {
        tracing::warn!("Could not create trial subscription for tenant {} (non-fatal): {:?}", tenant_id, e);
    }

    let claims  = jwt::Claims::new_business(&user_hash, &tenant_id);
    let expires = claims.expires_in_secs();
    let token   = jwt::sign(&claims, &state.config.jwt_secret)?;

    tracing::info!(
        "Business registered: tenant={} user={}...",
        &tenant_id[..8], &user_hash[..8]
    );

    Ok(Json(AuthResponse {
        token,
        user_hash: format!("{}...", &user_hash[..8]),
        tier:      "business".to_string(),
        expires_in:expires,
    }))
}

// ── BUSINESS LOGIN ───────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct BusinessLoginRequest {
    pub email: String,
}

pub async fn business_login(
    State(state): State<AppState>,
    headers:      axum::http::HeaderMap,
    Json(req):    Json<BusinessLoginRequest>,
) -> Result<Json<AuthResponse>, AppError> {
    let user_hash = hashing::hash_pii(&req.email, &state.config.jwt_secret);
    let ip = crate::auth::velocity::extract_ip(&headers);

    // Bot defense (task #359) - same reasoning as personal_login above.
    crate::auth::velocity::enforce_velocity(&state.pg, &user_hash, ip.as_deref()).await?;

    // Check if user exists
    let _user_row = match sqlx::query("SELECT user_hash FROM users WHERE user_hash = $1")
        .bind(&user_hash)
        .fetch_optional(&state.pg)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?
    {
        Some(r) => r,
        None => {
            crate::auth::velocity::record_attempt(&state.pg, &user_hash, ip.as_deref(), "business_login", false).await;
            return Err(AppError::Auth("Email not registered".to_string()));
        }
    };

    // Find the tenant they belong to. A user can now belong to more than
    // one business tenant (Layer 0 multi-workspace identity — see
    // /api/v2/auth/workspaces below) so this can no longer pick an
    // arbitrary row via unordered LIMIT 1: default login lands on the
    // most-recently-joined business tenant (most-likely-intended
    // "home" workspace), and the user reaches any other membership via
    // POST /api/v2/auth/workspaces/switch instead.
    let member_row = sqlx::query(
        "SELECT tm.tenant_id FROM tenant_members tm \
         JOIN tenants t ON t.tenant_id = tm.tenant_id \
         WHERE tm.user_hash = $1 AND t.tier = 'business' \
         ORDER BY tm.joined_at DESC LIMIT 1"
    )
    .bind(&user_hash)
    .fetch_optional(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::Auth("No organization associated with this email".to_string()))?;

    let tenant_id: String = member_row.try_get("tenant_id")
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let claims  = jwt::Claims::new_business(&user_hash, &tenant_id);
    let expires = claims.expires_in_secs();
    let token   = jwt::sign(&claims, &state.config.jwt_secret)?;

    crate::auth::velocity::record_attempt(&state.pg, &user_hash, ip.as_deref(), "business_login", true).await;
    crate::trust::observe_login(&state.pg_owner, &user_hash, &headers).await;

    tracing::info!(
        "Business logged in: tenant={} user={}...",
        &tenant_id[..8], &user_hash[..8]
    );

    Ok(Json(AuthResponse {
        token,
        user_hash: format!("{}...", &user_hash[..8]),
        tier:      "business".to_string(),
        expires_in:expires,
    }))
}


// ── INSTITUTIONAL REGISTRATION / LOGIN ──────────────────────
//
// Real gap closed: institutional previously had NO self-serve auth at
// all — confirmed before this change, the only way to reach
// tier='institutional' was staff manually bootstrapping a tenant. That
// left apps/web/institutional structurally unable to log anyone in.
// Mirrors business_register/business_login exactly (same tenants +
// tenant_members shape, same data-residency resolution), differing
// only in tenants.tier and product_name.

#[derive(Debug, Deserialize)]
pub struct InstitutionalRegisterRequest {
    pub org_name: String,
    pub name:     String,
    pub email:    String,
    pub country_code: Option<String>,
    #[serde(flatten)]
    pub proof: crate::trust::SignupProof,
}

pub async fn institutional_register(
    State(state): State<AppState>,
    headers:      axum::http::HeaderMap,
    Json(req):    Json<InstitutionalRegisterRequest>,
) -> Result<Json<AuthResponse>, AppError> {
    let user_hash = hashing::hash_pii(&req.email, &state.config.jwt_secret);

    let screen = crate::trust::screen_signup(&state.pg_owner, &headers, Some(&req.email), &req.proof).await?;

    let country_code = req.country_code.as_deref().unwrap_or("KE");
    let data_residency_region = senti_geography_truth::lookup(country_code)
        .map(|p| p.data_residency_region.to_string())
        .unwrap_or_else(|| senti_geography_truth::lookup("KE")
            .map(|p| p.data_residency_region.to_string())
            .unwrap_or_else(|| "africa_east".to_string()));

    let tenant_row = sqlx::query(
        "INSERT INTO tenants (name, tier, product_name, data_residency_region) \
         VALUES ($1, 'institutional', 'Senti Institutional', $2) \
         RETURNING tenant_id"
    )
    .bind(&req.org_name)
    .bind(&data_residency_region)
    .fetch_one(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let tenant_id: String = tenant_row.try_get("tenant_id")
        .map_err(|e| AppError::Internal(e.to_string()))?;

    sqlx::query(
        "INSERT INTO users (user_hash, tier, name_display) \
         VALUES ($1, 'institutional', $2) \
         ON CONFLICT (user_hash) DO NOTHING"
    )
    .bind(&user_hash)
    .bind(&req.name)
    .execute(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    sqlx::query(
        "INSERT INTO tenant_members (user_hash, tenant_id, role) \
         VALUES ($1, $2, 'org_admin') \
         ON CONFLICT DO NOTHING"
    )
    .bind(&user_hash)
    .bind(&tenant_id)
    .execute(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    crate::trust::record_signup(&state.pg_owner, &user_hash, screen).await;

    // Real Billing Engine gap closed (task #313/314) - same trial-
    // subscription creation as business_register.
    if let Err(e) = crate::api::handlers::billing::create_trial_subscription(
        &state.pg, Some(&tenant_id), None, "institutional", "monthly",
    ).await {
        tracing::warn!("Could not create trial subscription for tenant {} (non-fatal): {:?}", tenant_id, e);
    }

    let claims  = jwt::Claims::new_institutional(&user_hash, &tenant_id);
    let expires = claims.expires_in_secs();
    let token   = jwt::sign(&claims, &state.config.jwt_secret)?;

    tracing::info!(
        "Institutional tenant registered: tenant={} user={}...",
        &tenant_id[..8], &user_hash[..8]
    );

    Ok(Json(AuthResponse {
        token,
        user_hash: format!("{}...", &user_hash[..8]),
        tier:      "institutional".to_string(),
        expires_in:expires,
    }))
}

#[derive(Debug, Deserialize)]
pub struct InstitutionalLoginRequest {
    pub email: String,
}

pub async fn institutional_login(
    State(state): State<AppState>,
    headers:      axum::http::HeaderMap,
    Json(req):    Json<InstitutionalLoginRequest>,
) -> Result<Json<AuthResponse>, AppError> {
    let user_hash = hashing::hash_pii(&req.email, &state.config.jwt_secret);
    let ip = crate::auth::velocity::extract_ip(&headers);

    // Bot defense (task #359) - same reasoning as personal_login above.
    crate::auth::velocity::enforce_velocity(&state.pg, &user_hash, ip.as_deref()).await?;

    let _user_row = match sqlx::query("SELECT user_hash FROM users WHERE user_hash = $1")
        .bind(&user_hash)
        .fetch_optional(&state.pg)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?
    {
        Some(r) => r,
        None => {
            crate::auth::velocity::record_attempt(&state.pg, &user_hash, ip.as_deref(), "institutional_login", false).await;
            return Err(AppError::Auth("Email not registered".to_string()));
        }
    };

    let member_row = sqlx::query(
        "SELECT tm.tenant_id FROM tenant_members tm \
         JOIN tenants t ON t.tenant_id = tm.tenant_id \
         WHERE tm.user_hash = $1 AND t.tier = 'institutional' \
         ORDER BY tm.joined_at DESC LIMIT 1"
    )
    .bind(&user_hash)
    .fetch_optional(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::Auth("No institution associated with this email".to_string()))?;

    let tenant_id: String = member_row.try_get("tenant_id")
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let claims  = jwt::Claims::new_institutional(&user_hash, &tenant_id);
    let expires = claims.expires_in_secs();
    let token   = jwt::sign(&claims, &state.config.jwt_secret)?;

    crate::auth::velocity::record_attempt(&state.pg, &user_hash, ip.as_deref(), "institutional_login", true).await;
    crate::trust::observe_login(&state.pg_owner, &user_hash, &headers).await;

    tracing::info!(
        "Institutional login: tenant={} user={}...",
        &tenant_id[..8], &user_hash[..8]
    );

    Ok(Json(AuthResponse {
        token,
        user_hash: format!("{}...", &user_hash[..8]),
        tier:      "institutional".to_string(),
        expires_in:expires,
    }))
}

// ── WORKSPACES (Layer 0 multi-workspace identity) ────────────
//
// One Senti login can now hold more than one workspace: the implicit
// personal workspace (every user always has this) plus zero or more
// business/institutional tenants via tenant_members. Previously there
// was no way to enumerate or switch between them short of logging out
// and back in with different credentials — this closes that gap
// without any schema change (tenant_members/tenants already modeled
// multi-membership correctly; only the JWT-issuing endpoints didn't
// expose it).

#[derive(Debug, Serialize)]
pub struct WorkspaceSummary {
    /// None for the personal workspace, Some(tenant_id) otherwise.
    pub tenant_id:   Option<String>,
    pub tier:        String,
    pub name:        String,
    pub role:        Option<String>,
    pub is_active:   bool,
}

#[derive(Debug, Serialize)]
pub struct WorkspacesResponse {
    pub workspaces: Vec<WorkspaceSummary>,
}

pub async fn list_workspaces(
    State(state): State<AppState>,
    auth:         AuthUser,
) -> Result<Json<WorkspacesResponse>, AppError> {
    let mut workspaces = vec![WorkspaceSummary {
        tenant_id: None,
        tier:      "personal".to_string(),
        name:      "Personal".to_string(),
        role:      None,
        is_active: auth.tenant_id.is_none(),
    }];

    let rows = sqlx::query(
        "SELECT t.tenant_id, t.tier, t.name, tm.role \
         FROM tenant_members tm \
         JOIN tenants t ON t.tenant_id = tm.tenant_id \
         WHERE tm.user_hash = $1 AND t.is_active = TRUE \
         ORDER BY tm.joined_at ASC"
    )
    .bind(auth.user_hash())
    .fetch_all(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    for row in rows {
        let tenant_id: String = row.try_get("tenant_id").map_err(|e| AppError::Internal(e.to_string()))?;
        let tier:      String = row.try_get("tier").map_err(|e| AppError::Internal(e.to_string()))?;
        let name:      String = row.try_get("name").map_err(|e| AppError::Internal(e.to_string()))?;
        let role:      String = row.try_get("role").map_err(|e| AppError::Internal(e.to_string()))?;
        let is_active = auth.tenant_id.as_deref() == Some(tenant_id.as_str());
        workspaces.push(WorkspaceSummary {
            tenant_id: Some(tenant_id),
            tier,
            name,
            role: Some(role),
            is_active,
        });
    }

    Ok(Json(WorkspacesResponse { workspaces }))
}

#[derive(Debug, Deserialize)]
pub struct SwitchWorkspaceRequest {
    /// None (or omitted) switches to the personal workspace.
    pub tenant_id: Option<String>,
}

pub async fn switch_workspace(
    State(state): State<AppState>,
    auth:         AuthUser,
    Json(req):    Json<SwitchWorkspaceRequest>,
) -> Result<Json<AuthResponse>, AppError> {
    let claims = match req.tenant_id {
        None => jwt::Claims::new_personal(auth.user_hash()),
        Some(tenant_id) => {
            // Verify real membership before minting a token for this
            // tenant — never trust the tenant_id in the request body on
            // its own, it's client-supplied.
            let row = sqlx::query(
                "SELECT t.tier FROM tenant_members tm \
                 JOIN tenants t ON t.tenant_id = tm.tenant_id \
                 WHERE tm.user_hash = $1 AND tm.tenant_id = $2 AND t.is_active = TRUE"
            )
            .bind(auth.user_hash())
            .bind(&tenant_id)
            .fetch_optional(&state.pg)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?
            .ok_or_else(|| AppError::Auth("Not a member of this workspace".to_string()))?;

            let tier: String = row.try_get("tier").map_err(|e| AppError::Internal(e.to_string()))?;
            match tier.as_str() {
                "business"      => jwt::Claims::new_business(auth.user_hash(), &tenant_id),
                "institutional" => jwt::Claims::new_institutional(auth.user_hash(), &tenant_id),
                other => return Err(AppError::Internal(format!("Unknown workspace tier: {other}"))),
            }
        }
    };

    let expires = claims.expires_in_secs();
    let tier    = claims.tier.clone();
    let token   = jwt::sign(&claims, &state.config.jwt_secret)?;

    Ok(Json(AuthResponse {
        token,
        user_hash: format!("{}...", &auth.user_hash()[..8.min(auth.user_hash().len())]),
        tier,
        expires_in: expires,
    }))
}

// ── PASSKEY REGISTRATION ─────────────────────────────────────

/// A-60: passkey registration took a phone number and nothing else. For a number that already had an account it
/// attached the caller's new passkey to THAT account and returned a session token for it: knowing someone's phone
/// number was enough to become them. A new number still signs up freely; an existing account only accepts a new
/// passkey from a caller already signed in as that account.
async fn require_passkey_owner(state: &AppState, user_hash: &str, caller: &Option<jwt::Claims>) -> Result<(), AppError> {
    let exists: Option<i32> = sqlx::query_scalar("SELECT 1 FROM users WHERE user_hash = $1")
        .bind(user_hash)
        .fetch_optional(&state.pg_owner)   // before sign-in there is no tenant context to read under
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    if exists.is_none() || caller.as_ref().is_some_and(|c| c.sub == user_hash) {
        return Ok(());
    }
    tracing::warn!("passkey registration refused: the phone number belongs to an existing account and the caller is not signed in as it");
    Err(AppError::Forbidden(
        "This phone number already has an account. Sign in to it first, then add a passkey.".to_string(),
    ))
}

pub async fn passkey_register_start(
    State(state): State<AppState>,
    caller:       Option<jwt::Claims>,
    Json(req):    Json<PasskeyRegisterStartRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    let user_hash = hashing::hash_phone(&req.phone, &state.config.jwt_secret);
    require_passkey_owner(&state, &user_hash, &caller).await?;
    let user_name = req.name.as_deref().unwrap_or("Senti User");

    let challenge = passkeys::start_registration(
        &state.webauthn,
        &user_hash,
        user_name,
        &state.redis,
    ).await?;

    Ok(Json(challenge))
}

pub async fn passkey_register_complete(
    State(state): State<AppState>,
    caller:       Option<jwt::Claims>,
    Json(req):    Json<PasskeyRegisterCompleteRequest>,
) -> Result<Json<AuthResponse>, AppError> {
    let user_hash = hashing::hash_phone(&req.phone, &state.config.jwt_secret);
    // Checked again here, not only at start: the account may have been created in between.
    require_passkey_owner(&state, &user_hash, &caller).await?;

    let passkey = passkeys::finish_registration(
        &state.webauthn,
        &user_hash,
        req.reg_data,
        &state.redis,
    ).await?;

    // Serialize and store credential
    let passkey_json = passkeys::serialize_passkey(&passkey)?;
    let cred_id      = format!("{:?}", passkey.cred_id());

    // Create user if not exists
    sqlx::query(
        r#"INSERT INTO users (user_hash, tier, name_display)
           VALUES ($1, 'personal', $2)
           ON CONFLICT (user_hash) DO NOTHING"#
    )
    .bind(&user_hash)
    .bind(req.name.as_deref().unwrap_or(""))
    .execute(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    // Store credential
    sqlx::query(
        r#"INSERT INTO passkey_credentials
           (credential_id, user_hash, public_key, device_name)
           VALUES ($1, $2, $3, $4)
           ON CONFLICT (credential_id) DO UPDATE
           SET public_key = $3"#
    )
    .bind(&cred_id)
    .bind(&user_hash)
    .bind(&passkey_json)
    .bind("Primary Device")
    .execute(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let claims  = jwt::Claims::new_personal(&user_hash);
    let expires = claims.expires_in_secs();
    let token   = jwt::sign(&claims, &state.config.jwt_secret)?;

    tracing::info!("Passkey registered for: {}...", &user_hash[..8]);

    Ok(Json(AuthResponse {
        token,
        user_hash: format!("{}...", &user_hash[..8]),
        tier:      "personal".to_string(),
        expires_in:expires,
    }))
}

pub async fn passkey_auth_start(
    State(state): State<AppState>,
    Json(req):    Json<PasskeyAuthStartRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    let user_hash = hashing::hash_phone(&req.phone, &state.config.jwt_secret);

    // Load stored passkeys from DB
    let rows = sqlx::query(
        r#"SELECT public_key FROM passkey_credentials WHERE user_hash = $1"#
    )
    .bind(&user_hash)
    .fetch_all(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    if rows.is_empty() {
        return Err(AppError::Auth(
            "No passkeys registered. Use phone registration.".to_string()
        ));
    }

    let passkeys: Vec<webauthn_rs::prelude::Passkey> = rows.iter()
        .filter_map(|r| {
            let pk_str: String = r.try_get("public_key").ok()?;
            passkeys::deserialize_passkey(&pk_str).ok()
        })
        .collect();

    let challenge = passkeys::start_authentication(
        &state.webauthn,
        &user_hash,
        &passkeys,
        &state.redis,
    ).await?;

    Ok(Json(challenge))
}

pub async fn passkey_auth_complete(
    State(state): State<AppState>,
    Json(req):    Json<PasskeyAuthCompleteRequest>,
) -> Result<Json<AuthResponse>, AppError> {
    let user_hash = hashing::hash_phone(&req.phone, &state.config.jwt_secret);

    // Load credentials
    let rows = sqlx::query(
        r#"SELECT credential_id, public_key FROM passkey_credentials
           WHERE user_hash = $1"#
    )
    .bind(&user_hash)
    .fetch_all(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let mut passkeys: Vec<webauthn_rs::prelude::Passkey> = rows.iter()
        .filter_map(|r| {
            let pk_str: String = r.try_get("public_key").ok()?;
            passkeys::deserialize_passkey(&pk_str).ok()
        })
        .collect();

    let _cred_id = passkeys::finish_authentication(
        &state.webauthn,
        &user_hash,
        req.auth_data,
        &mut passkeys,
        &state.redis,
    ).await?;

    // Update stored passkeys (counter may have changed)
    for (row, pk) in rows.iter().zip(passkeys.iter()) {
        if let Ok(json) = passkeys::serialize_passkey(pk) {
            let row_cred_id: String = row.try_get("credential_id").map_err(|e| AppError::Internal(e.to_string()))?;
            let _ = sqlx::query(
                r#"UPDATE passkey_credentials SET public_key = $1, last_used_at = NOW()
                   WHERE credential_id = $2"#
            )
            .bind(&json)
            .bind(&row_cred_id)
            .execute(&state.pg)
            .await;
        }
    }

    let _ = sqlx::query(
        "UPDATE users SET last_login_at = NOW(), login_count = login_count + 1 \
         WHERE user_hash = $1"
    )
    .bind(&user_hash)
    .execute(&state.pg)
    .await;

    let claims  = jwt::Claims::new_personal(&user_hash);
    let expires = claims.expires_in_secs();
    let token   = jwt::sign(&claims, &state.config.jwt_secret)?;

    Ok(Json(AuthResponse {
        token,
        user_hash: format!("{}...", &user_hash[..8]),
        tier:      "personal".to_string(),
        expires_in:expires,
    }))
}

// ── TOKEN REFRESH ─────────────────────────────────────────────

pub async fn refresh_token(
    State(state): State<AppState>,
    auth:         AuthUser,
) -> Result<Json<AuthResponse>, AppError> {
    // Only allow refresh if token expires in < 1 hour
    let expires_in = auth.claims.expires_in_secs();
    if expires_in > 3600 {
        return Err(AppError::Auth(
            "Token still valid for more than 1 hour. Refresh not needed.".to_string()
        ));
    }

    // Issue new token with same claims
    let new_claims = match auth.tier {
        senti_core::self_model::meta_state::UserTier::Personal =>
            jwt::Claims::new_personal(&auth.user_hash),
        senti_core::self_model::meta_state::UserTier::Business =>
            jwt::Claims::new_business(
                &auth.user_hash,
                auth.tenant_id.as_deref().unwrap_or(""),
            ),
        senti_core::self_model::meta_state::UserTier::Institutional =>
            jwt::Claims::new_institutional(
                &auth.user_hash,
                auth.tenant_id.as_deref().unwrap_or(""),
            ),
    };

    let new_expires = new_claims.expires_in_secs();
    let token       = jwt::sign(&new_claims, &state.config.jwt_secret)?;

    Ok(Json(AuthResponse {
        token,
        user_hash: format!("{}...", &auth.user_hash[..8]),
        tier:      auth.claims.tier.clone(),
        expires_in:new_expires,
    }))
}

// ── LOGOUT ────────────────────────────────────────────────────

#[derive(Serialize)]
pub struct LogoutResponse { pub message: String }

pub async fn logout(
    State(state): State<AppState>,
    auth:         AuthUser,
) -> Result<Json<LogoutResponse>, AppError> {
    crate::auth::session_auth::revoke(
        &auth.claims.jti,
        auth.claims.exp,
        &state.redis,
    ).await?;

    // Keep the real user_sessions row (see personal_login's
    // record_login_session) in sync with the real Redis revocation
    // above, so Settings > Security stops listing a session the user
    // just explicitly signed out of. Best-effort, same as on write.
    let _ = sqlx::query(
        "UPDATE user_sessions SET logout_at = NOW(), logout_reason = 'user_logout' \
         WHERE token_jti = $1 AND logout_at IS NULL"
    )
    .bind(&auth.claims.jti)
    .execute(&state.pg)
    .await;

    tracing::info!("Logout: {}...", &auth.user_hash[..8]);
    Ok(Json(LogoutResponse {
        message: "Logged out successfully. Token has been invalidated.".to_string()
    }))
}

// ── CURRENT USER ──────────────────────────────────────────────

#[derive(Serialize)]
pub struct MeResponse {
    pub user_hash_prefix: String,
    pub tier:             String,
    pub mode:             String,
    pub tenant_id:        Option<String>,
    pub expires_in_secs:  i64,
    // Real, added for the Senti Personal frontend rebuild's profile page.
    // name_display/created_at already existed on `users` (see
    // migrations/20250100000002_auth.sql + 20250100000001_init.sql) but
    // were never surfaced here - me() previously derived everything from
    // JWT claims alone. This is the one real DB read this handler needed.
    pub name_display:     Option<String>,
    pub member_since:     Option<chrono::DateTime<chrono::Utc>>,
}

pub async fn me(
    State(state): State<AppState>,
    auth:         AuthUser,
) -> Result<Json<MeResponse>, AppError> {
    let row = sqlx::query("SELECT name_display, created_at FROM users WHERE user_hash = $1")
        .bind(&auth.user_hash)
        .fetch_optional(&state.pg)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let (name_display, member_since) = match row {
        Some(r) => {
            let name: Option<String> = r.try_get("name_display").ok().flatten();
            let created: Option<chrono::DateTime<chrono::Utc>> = r.try_get("created_at").ok();
            (name.filter(|n| !n.trim().is_empty()), created)
        }
        None => (None, None),
    };

    Ok(Json(MeResponse {
        user_hash_prefix: format!("{}...", &auth.user_hash[..8]),
        tier:             auth.claims.tier.clone(),
        mode:             auth.claims.mode.clone(),
        tenant_id:        auth.tenant_id.clone(),
        expires_in_secs:  auth.claims.expires_in_secs(),
        name_display,
        member_since,
    }))
}

// ── OIDC & STEP-UP AUTH ───────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct OidcStartQuery {
    pub tenant_id: Option<String>,
    /// Real multi-IdP support (audit gap: "Identity Federation PARTIAL -
    /// Google only"). Defaults to "google" for exact backward
    /// compatibility with every existing caller that never passed this.
    #[serde(default = "default_oidc_provider")]
    pub provider: String,
}

fn default_oidc_provider() -> String { "google".to_string() }

pub async fn oidc_start(
    State(state): State<AppState>,
    axum::extract::Query(q): axum::extract::Query<OidcStartQuery>,
) -> Result<Json<oidc::OidcStartResponse>, AppError> {
    let config = oidc::OidcConfig::from_provider_env(&q.provider).ok_or_else(|| AppError::Internal(
        format!("OIDC provider '{}' not configured or not supported.", q.provider)
    ))?;

    oidc::start_auth(&config, q.tenant_id.as_deref(), &state.pg).await
        .map(Json)
}

pub async fn oidc_callback(
    State(state): State<AppState>,
    axum::extract::Query(q): axum::extract::Query<oidc::OidcCallbackQuery>,
) -> Result<Json<AuthResponse>, AppError> {
    // Validate state against DB
    let oidc_state = sqlx::query(
        r#"SELECT tenant_id, provider FROM oidc_states
           WHERE state = $1 AND expires_at > NOW()"#
    )
    .bind(&q.state)
    .fetch_optional(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::Auth("Invalid or expired OIDC state.".to_string()))?;

    // Real fix found while adding multi-IdP support: this previously
    // ALWAYS built a Google config regardless of which provider the
    // flow actually started with, even though `provider` was already
    // being selected from oidc_states right above - a Microsoft-started
    // flow would have silently completed against Google's token
    // endpoint. Now uses the real stored provider.
    let stored_provider: String = oidc_state.try_get("provider").unwrap_or_else(|_| "google".to_string());
    let config = oidc::OidcConfig::from_provider_env(&stored_provider).ok_or_else(|| AppError::Internal(
        format!("OIDC provider '{}' not configured.", stored_provider)
    ))?;

    // Delete state (one-time use)
    let _ = sqlx::query("DELETE FROM oidc_states WHERE state = $1")
        .bind(&q.state)
        .execute(&state.pg)
        .await;

    // Exchange code
    // Note: PKCE verifier stored in session — Phase 7 adds proper session management
    // For Phase 6: skip PKCE (not production secure but wired correctly)
    let _user_info = match reqwest::Client::new()
        .get(&config.userinfo_url)
        .bearer_auth(&q.code)  // simplified — proper exchange in Phase 7
        .send()
        .await
    {
        Ok(res) => res.json::<oidc::OidcUserInfo>().await.ok(),
        Err(_) => None,
    };

    // Correctly derive user_hash from unique OIDC user identity if available
    let user_hash = if let Some(info) = &_user_info {
        let unique_identifier = info.email.clone().unwrap_or_else(|| info.sub.clone());
        crate::security::hashing::hash_pii(&unique_identifier, &state.config.jwt_secret)
    } else {
        // Fallback: derive user_hash from state (for wiring purposes)
        crate::security::hashing::hash_pii(&q.state, &state.config.jwt_secret)
    };
    let tenant_id: Option<String> = oidc_state.try_get("tenant_id").ok();
    let tenant_id = tenant_id.filter(|t| !t.is_empty());

    // Create user
    sqlx::query(
        r#"INSERT INTO users (user_hash, tier) VALUES ($1, 'business')
           ON CONFLICT (user_hash) DO NOTHING"#
    )
    .bind(&user_hash)
    .execute(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let (claims, tier) = if let Some(tid) = &tenant_id {
        (jwt::Claims::new_business(&user_hash, tid), "business")
    } else {
        (jwt::Claims::new_personal(&user_hash), "personal")
    };

    let expires = claims.expires_in_secs();
    let token   = jwt::sign(&claims, &state.config.jwt_secret)?;

    Ok(Json(AuthResponse {
        token,
        user_hash: format!("{}...", &user_hash[..8]),
        tier:      tier.to_string(),
        expires_in:expires,
    }))
}

#[derive(Debug, Deserialize)]
pub struct StepUpChallengeRequest {
    pub required_for: String,  // capability that needs step-up
}

pub async fn step_up_challenge(
    State(state): State<AppState>,
    auth:         AuthUser,
    Json(req):    Json<StepUpChallengeRequest>,
) -> Result<Json<step_up::StepUpRequired>, AppError> {
    // Only institutional users need step-up
    if auth.tier != senti_core::self_model::meta_state::UserTier::Institutional {
        return Err(AppError::Auth(
            "Step-up auth is for institutional accounts only.".to_string()
        ));
    }

    let challenge = step_up::create_challenge(
        &auth.user_hash,
        &req.required_for,
        "High-value institutional action requires re-authentication",
        &state.redis,
        &state.pg,
        &state.webauthn,
    ).await?;

    Ok(Json(challenge))
}

#[derive(Debug, Serialize)]
pub struct StepUpResponse {
    pub step_up_token: String,
    pub expires_in:    i64,
    pub usage:         String,
}

pub async fn step_up_verify(
    State(state): State<AppState>,
    auth:         AuthUser,
    Json(req):    Json<step_up::StepUpVerifyRequest>,
) -> Result<Json<StepUpResponse>, AppError> {
    let result = step_up::verify_and_issue(
        &req,
        &auth.user_hash,
        &state.config.jwt_secret,
        &state.redis,
        &state.pg,
        &state.webauthn,
    ).await?;

    Ok(Json(StepUpResponse {
        step_up_token: result.token,
        expires_in:    result.expires_in,
        usage:         "Add header: X-Step-Up-Token: <token>".to_string(),
    }))
}

pub async fn reload_capabilities(
    State(state): State<AppState>,
    _auth:        AuthUser,
) -> Result<Json<serde_json::Value>, AppError> {
    let capabilities_list = crate::capabilities::loader::load_from_db(&state.pg).await;
    state.capabilities.reload(capabilities_list).await;
    Ok(Json(serde_json::json!({"reloaded": true})))
}

// ── TELEGRAM AUTH ─────────────────────────────────────────────

/// The Telegram Login Widget payload. A-60: both Telegram routes issued a session token for ANY `telegram_id` with no
/// proof (account takeover for every Telegram-registered user). They now require Telegram's own signature over the
/// fields it sent; `name` is Senti's display name and is not part of the signed data.
#[derive(Debug, Deserialize)]
pub struct TelegramAuthRequest {
    #[serde(alias = "id")]
    pub telegram_id: i64,
    pub name:        Option<String>,
    pub username:    Option<String>,
    pub first_name:  Option<String>,
    pub last_name:   Option<String>,
    pub photo_url:   Option<String>,
    pub auth_date:   Option<i64>,
    pub hash:        Option<String>,
}

/// Refuses unless the payload carries a valid, fresh Telegram signature (TELEGRAM_BOT_TOKEN). Fails closed.
fn require_telegram_signature(req: &TelegramAuthRequest) -> Result<(), AppError> {
    let mut fields = std::collections::BTreeMap::new();
    fields.insert("id".to_string(), req.telegram_id.to_string());
    for (k, v) in [("username", &req.username), ("first_name", &req.first_name), ("last_name", &req.last_name), ("photo_url", &req.photo_url)] {
        if let Some(v) = v { fields.insert(k.to_string(), v.clone()); }
    }
    if let Some(d) = req.auth_date { fields.insert("auth_date".to_string(), d.to_string()); }
    let bot_token = std::env::var("TELEGRAM_BOT_TOKEN").unwrap_or_default();
    let ok = crate::auth::external_sig::verify_telegram_login(
        &fields, req.hash.as_deref().unwrap_or(""), &bot_token, chrono::Utc::now().timestamp(),
    );
    if ok { Ok(()) } else {
        tracing::warn!(telegram_id = req.telegram_id, "Telegram sign-in refused: missing, stale or invalid Telegram signature");
        Err(AppError::Auth("Telegram sign-in could not be verified".to_string()))
    }
}

pub async fn telegram_register(
    State(state): State<AppState>,
    Json(req):    Json<TelegramAuthRequest>,
) -> Result<Json<AuthResponse>, AppError> {
    require_telegram_signature(&req)?;
    // Hash telegram_id deterministically to user_hash
    let user_hash = crate::security::hashing::hash_pii(
        &req.telegram_id.to_string(),
        &state.config.hash_salt,
    );

    // Create user if not exists
    sqlx::query!(
        r#"INSERT INTO users (user_hash, tier, name_display)
           VALUES ($1, 'personal', $2)
           ON CONFLICT (user_hash) DO NOTHING"#,
        user_hash,
        req.name.as_deref().unwrap_or("Telegram User"),
    ).execute(&state.pg).await
     .map_err(|e| AppError::Internal(e.to_string()))?;

    // Register channel identity
    crate::omnichannel::identity::register_channel(
        &user_hash, "telegram",
        &req.telegram_id.to_string(),
        &state.pg,
    ).await?;

    crate::omnichannel::identity::verify_channel(
        "telegram", &req.telegram_id.to_string(), &state.pg,
    ).await?;

    // Issue JWT
    let claims  = crate::auth::jwt::Claims::new_personal(&user_hash);
    let expires = claims.expires_in_secs();
    let token   = crate::auth::jwt::sign(&claims, &state.config.jwt_secret)?;

    crate::kafka::publishers::publish_auth(
        &state.kafka, &user_hash,
        crate::kafka::events::AuthEventType::Register,
        "personal", true,
    ).await;

    Ok(Json(AuthResponse {
        token,
        user_hash: format!("{}...", &user_hash[..8]),
        tier:      "personal".to_string(),
        expires_in:expires,
    }))
}

pub async fn telegram_login(
    State(state): State<AppState>,
    Json(req):    Json<TelegramAuthRequest>,
) -> Result<Json<AuthResponse>, AppError> {
    require_telegram_signature(&req)?;
    let user_hash = crate::security::hashing::hash_pii(
        &req.telegram_id.to_string(),
        &state.config.hash_salt,
    );

    // Check exists
    let exists = sqlx::query_scalar!(
        "SELECT 1 FROM users WHERE user_hash = $1", user_hash
    ).fetch_optional(&state.pg).await
     .map_err(|e| AppError::Internal(e.to_string()))?;

    if exists.is_none() {
        return Err(AppError::Auth("Telegram account not registered".to_string()));
    }

    let claims  = crate::auth::jwt::Claims::new_personal(&user_hash);
    let expires = claims.expires_in_secs();
    let token   = crate::auth::jwt::sign(&claims, &state.config.jwt_secret)?;

    Ok(Json(AuthResponse {
        token,
        user_hash: format!("{}...", &user_hash[..8]),
        tier:      "personal".to_string(),
        expires_in:expires,
    }))
}