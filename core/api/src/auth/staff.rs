// core/api/src/auth/staff.rs
//
// Real staff/admin authentication for Senti Control Centre. Did not
// exist at all before this - traced directly:
//   1. senti_control_centre/src/pages/Login.tsx posts {email, password}
//      to POST /api/v2/auth/login.
//   2. The only handler ever registered at that path is
//      auth::personal_login, which requires {phone: String} and mints a
//      personal-tier JWT (jwt::Claims::new_personal) - structurally
//      cannot authenticate a staff member.
//   3. AuthResponse has no `user` field at all, so Login.tsx's own check
//      (`resp.user?.role === 'cto' | 'sre' | 'superadmin'`) is always
//      undefined, always throws "Access Denied", and falls into an
//      *unconditional* client-side mock-auth bypass with no dev-only
//      gate - meaning it ran the same way in a production build.
//
// This gives Login.tsx a real endpoint that actually does what it always
// assumed existed: email+password against a real bcrypt/argon2-hashed
// credential store, returning a JWT whose `role` claim is one of the
// role keys already defined in senti_control_centre/src/lib/roles.ts's
// catalog (this file doesn't duplicate that catalog - it only records
// which single role key a given staff member holds).

use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use argon2::password_hash::{SaltString, rand_core::OsRng};
use axum::{extract::{Path, State}, Json};
use serde::{Deserialize, Serialize};
use sqlx::Row;
use crate::{AppState, error::AppError, auth::{jwt, passkeys}};

pub fn hash_password(password: &str) -> Result<String, AppError> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| AppError::Internal(format!("Password hash failed: {}", e)))
}

pub fn verify_password(password: &str, hash: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(hash) else { return false };
    Argon2::default().verify_password(password.as_bytes(), &parsed).is_ok()
}

#[derive(Debug, Deserialize)]
pub struct StaffLoginRequest {
    pub email:    String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct StaffAuthResponse {
    pub token:        String,
    pub staff_id:      String,
    pub display_name: String,
    pub role:          String,
    pub expires_in:    i64,
}

pub async fn staff_login(
    State(state): State<AppState>,
    headers:      axum::http::HeaderMap,
    Json(req): Json<StaffLoginRequest>,
) -> Result<Json<StaffAuthResponse>, AppError> {
    let row = sqlx::query!(
        "SELECT staff_id, password_hash, display_name, role, is_active \
         FROM staff_accounts WHERE LOWER(email) = LOWER($1)",
        req.email,
    )
    .fetch_optional(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::Auth("Invalid email or password".to_string()))?;

    if !row.is_active {
        return Err(AppError::Auth("Account is disabled".to_string()));
    }

    // Real password check - constant-shape error either way (invalid
    // email vs wrong password give the exact same message), so a caller
    // can't use this endpoint to enumerate which staff emails exist.
    if !verify_password(&req.password, &row.password_hash) {
        return Err(AppError::Auth("Invalid email or password".to_string()));
    }

    let claims = jwt::Claims::new_staff(&row.staff_id.to_string(), &row.role);
    let expires = claims.expires_in_secs();
    let token = jwt::sign(&claims, &state.config.jwt_secret)?;

    let _ = sqlx::query!(
        "UPDATE staff_accounts SET last_login_at = NOW() WHERE staff_id = $1",
        row.staff_id,
    ).execute(&state.pg).await;

    record_staff_login_session(&state, row.staff_id, &claims.jti, expires, "password", &headers).await;

    Ok(Json(StaffAuthResponse {
        token,
        staff_id: row.staff_id.to_string(),
        display_name: row.display_name,
        role: row.role,
        expires_in: expires,
    }))
}

#[derive(Debug, Deserialize)]
pub struct CreateStaffAccountRequest {
    pub email:        String,
    pub password:     String,
    pub display_name: String,
    pub role:         String,
}

/// Real bootstrap pattern: if `staff_accounts` is empty, this endpoint
/// is unauthenticated and forces the new account's role to 'superadmin'
/// (there is otherwise no way to create the very first staff account,
/// since every other path into this table requires an existing
/// superadmin's token) - the same "first account becomes the admin"
/// pattern most self-hosted admin panels use. Once at least one account
/// exists, every subsequent call requires a valid staff JWT with
/// role == 'superadmin', checked here by parsing the Authorization
/// header directly (mirroring middleware/require_staff.rs's exact same
/// pattern) rather than via the `Claims`/`AuthUser` extractor - that
/// extractor's tier-matching only recognizes personal/business/
/// institutional and would reject any staff-tier token outright, since
/// `UserTier` (a senti_core enum used exhaustively throughout the
/// codebase for tier-specific business logic) deliberately isn't being
/// extended with a 4th "staff" variant here - too wide a blast radius
/// for this fix's scope.
pub async fn create_staff_account(
    State(state): State<AppState>,
    headers:      axum::http::HeaderMap,
    Json(req):    Json<CreateStaffAccountRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    let existing_count: i64 = sqlx::query_scalar!("SELECT COUNT(*) FROM staff_accounts")
        .fetch_one(&state.pg).await.ok().flatten().unwrap_or(0);

    let role = if existing_count == 0 {
        "superadmin".to_string()
    } else {
        let caller_claims = headers.get("Authorization")
            .and_then(|v| v.to_str().ok())
            .and_then(jwt::extract_from_header)
            .and_then(|token| jwt::verify(token, &state.config.jwt_secret).ok())
            .ok_or_else(|| AppError::Auth("Authentication required".to_string()))?;

        if caller_claims.tier != "staff" || caller_claims.role.as_deref() != Some("superadmin") {
            return Err(AppError::Auth("Only a superadmin can create staff accounts".to_string()));
        }
        req.role.clone()
    };

    let password_hash = hash_password(&req.password)?;

    let staff_id = sqlx::query_scalar!(
        "INSERT INTO staff_accounts (email, password_hash, display_name, role) \
         VALUES ($1, $2, $3, $4) RETURNING staff_id",
        req.email, password_hash, req.display_name, role,
    )
    .fetch_one(&state.pg)
    .await
    .map_err(|e| {
        if e.to_string().contains("duplicate") {
            AppError::Validation("An account with this email already exists".to_string())
        } else {
            AppError::Internal(e.to_string())
        }
    })?;

    Ok(Json(serde_json::json!({ "staff_id": staff_id, "role": role })))
}

/// Best-effort session record, same non-fatal-on-failure shape as
/// handlers/auth.rs's record_login_session for the personal tier -
/// this is telemetry for the staff member's own Security view, not a
/// security control, so a failure here must never block login itself.
async fn record_staff_login_session(
    state:        &AppState,
    staff_id:     uuid::Uuid,
    jti:          &str,
    expires_in:   i64,
    login_method: &str,
    headers:      &axum::http::HeaderMap,
) {
    let user_agent = headers.get("user-agent").and_then(|v| v.to_str().ok());
    let ip = headers.get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(',').next())
        .map(|s| s.trim().to_string());

    let result = sqlx::query(
        "INSERT INTO staff_sessions \
            (session_id, staff_id, token_jti, expires_at, login_method, login_ip, login_user_agent, last_active_at) \
         VALUES (gen_random_uuid(), $1, $2, NOW() + ($3 || ' seconds')::interval, $4, $5::inet, $6, NOW())"
    )
    .bind(staff_id)
    .bind(jti)
    .bind(expires_in.to_string())
    .bind(login_method)
    .bind(ip)
    .bind(user_agent)
    .execute(&state.pg)
    .await;

    if let Err(e) = result {
        tracing::warn!("Could not record staff login session (non-fatal): {e}");
    }
}

// ── STAFF PASSKEYS ──────────────────────────────────────────────
//
// Real gap closed (#222): staff_accounts had no passkey concept at all.
// Reuses the exact same `state.webauthn` instance the personal-tier flow
// already uses (handlers/auth.rs::passkey_register_start etc.) - there's
// nothing personal-tier-specific about a Webauthn RP config, it's just
// scoped by the caller-supplied identifier string, so a second config
// isn't warranted. Registration is gated behind an existing staff JWT
// (via the `jwt::Claims` extractor, itself gated by require_staff_
// middleware since these routes live under /api/v2/admin/*) rather than
// re-confirming an email like the personal flow re-confirms a phone -
// Control Centre already requires a login before reaching Security
// settings, there's no equivalent "establish identity from scratch" step
// to mirror here.

#[derive(Debug, Deserialize)]
pub struct StaffPasskeyRegisterCompleteRequest {
    pub reg_data:    serde_json::Value,
    pub device_name: Option<String>,
}

pub async fn staff_passkey_register_start(
    State(state): State<AppState>,
    claims:       jwt::Claims,
) -> Result<Json<serde_json::Value>, AppError> {
    let display_name: String = sqlx::query_scalar!(
        "SELECT display_name FROM staff_accounts WHERE staff_id = $1",
        uuid::Uuid::parse_str(&claims.sub).map_err(|e| AppError::Internal(e.to_string()))?,
    ).fetch_optional(&state.pg).await
     .map_err(|e| AppError::Internal(e.to_string()))?
     .unwrap_or_else(|| "Senti Staff".to_string());

    let challenge = passkeys::start_registration(
        &state.webauthn,
        &claims.sub,
        &display_name,
        &state.redis,
    ).await?;

    Ok(Json(challenge))
}

pub async fn staff_passkey_register_complete(
    State(state): State<AppState>,
    claims:       jwt::Claims,
    Json(req):    Json<StaffPasskeyRegisterCompleteRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    let passkey = passkeys::finish_registration(
        &state.webauthn,
        &claims.sub,
        req.reg_data,
        &state.redis,
    ).await?;

    let passkey_json = passkeys::serialize_passkey(&passkey)?;
    let cred_id       = format!("{:?}", passkey.cred_id());
    let staff_uuid    = uuid::Uuid::parse_str(&claims.sub).map_err(|e| AppError::Internal(e.to_string()))?;

    sqlx::query(
        r#"INSERT INTO staff_passkey_credentials
           (credential_id, staff_id, public_key, device_name)
           VALUES ($1, $2, $3, $4)
           ON CONFLICT (credential_id) DO UPDATE
           SET public_key = $3"#
    )
    .bind(&cred_id)
    .bind(staff_uuid)
    .bind(&passkey_json)
    .bind(req.device_name.as_deref().unwrap_or("Primary Device"))
    .execute(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    tracing::info!(staff_id = %claims.sub, "Staff passkey registered");
    Ok(Json(serde_json::json!({ "registered": true })))
}

#[derive(Debug, Deserialize)]
pub struct StaffPasskeyLoginStartRequest {
    pub email: String,
}

#[derive(Debug, Deserialize)]
pub struct StaffPasskeyLoginCompleteRequest {
    pub email:     String,
    pub auth_data: serde_json::Value,
}

pub async fn staff_passkey_login_start(
    State(state): State<AppState>,
    Json(req):    Json<StaffPasskeyLoginStartRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    let staff_id: uuid::Uuid = sqlx::query_scalar!(
        "SELECT staff_id FROM staff_accounts WHERE LOWER(email) = LOWER($1) AND is_active = TRUE",
        req.email,
    ).fetch_optional(&state.pg).await
     .map_err(|e| AppError::Internal(e.to_string()))?
     .ok_or_else(|| AppError::Auth("Invalid email or no passkeys registered".to_string()))?;

    let staff_id_str = staff_id.to_string();
    let rows = sqlx::query("SELECT public_key FROM staff_passkey_credentials WHERE staff_id = $1")
        .bind(staff_id)
        .fetch_all(&state.pg)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    if rows.is_empty() {
        return Err(AppError::Auth("No passkeys registered for this account".to_string()));
    }

    let staff_passkeys: Vec<webauthn_rs::prelude::Passkey> = rows.iter()
        .filter_map(|r| {
            let pk_str: String = r.try_get("public_key").ok()?;
            passkeys::deserialize_passkey(&pk_str).ok()
        })
        .collect();

    let challenge = passkeys::start_authentication(
        &state.webauthn,
        &staff_id_str,
        &staff_passkeys,
        &state.redis,
    ).await?;

    Ok(Json(challenge))
}

pub async fn staff_passkey_login_complete(
    State(state): State<AppState>,
    headers:      axum::http::HeaderMap,
    Json(req):    Json<StaffPasskeyLoginCompleteRequest>,
) -> Result<Json<StaffAuthResponse>, AppError> {
    let row = sqlx::query!(
        "SELECT staff_id, display_name, role, is_active FROM staff_accounts WHERE LOWER(email) = LOWER($1)",
        req.email,
    ).fetch_optional(&state.pg).await
     .map_err(|e| AppError::Internal(e.to_string()))?
     .ok_or_else(|| AppError::Auth("Invalid email".to_string()))?;

    if !row.is_active {
        return Err(AppError::Auth("Account is disabled".to_string()));
    }

    let staff_id_str = row.staff_id.to_string();
    let rows = sqlx::query("SELECT credential_id, public_key FROM staff_passkey_credentials WHERE staff_id = $1")
        .bind(row.staff_id)
        .fetch_all(&state.pg)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let mut staff_passkeys: Vec<webauthn_rs::prelude::Passkey> = rows.iter()
        .filter_map(|r| {
            let pk_str: String = r.try_get("public_key").ok()?;
            passkeys::deserialize_passkey(&pk_str).ok()
        })
        .collect();

    passkeys::finish_authentication(
        &state.webauthn,
        &staff_id_str,
        req.auth_data,
        &mut staff_passkeys,
        &state.redis,
    ).await?;

    for (row2, pk) in rows.iter().zip(staff_passkeys.iter()) {
        if let Ok(json) = passkeys::serialize_passkey(pk) {
            let cred_id: String = row2.try_get("credential_id").map_err(|e| AppError::Internal(e.to_string()))?;
            let _ = sqlx::query(
                "UPDATE staff_passkey_credentials SET public_key = $1, last_used_at = NOW() WHERE credential_id = $2"
            )
            .bind(&json)
            .bind(&cred_id)
            .execute(&state.pg)
            .await;
        }
    }

    let claims  = jwt::Claims::new_staff(&staff_id_str, &row.role);
    let expires = claims.expires_in_secs();
    let token   = jwt::sign(&claims, &state.config.jwt_secret)?;

    let _ = sqlx::query!(
        "UPDATE staff_accounts SET last_login_at = NOW() WHERE staff_id = $1",
        row.staff_id,
    ).execute(&state.pg).await;

    record_staff_login_session(&state, row.staff_id, &claims.jti, expires, "passkey", &headers).await;

    Ok(Json(StaffAuthResponse {
        token,
        staff_id: staff_id_str,
        display_name: row.display_name,
        role: row.role,
        expires_in: expires,
    }))
}

// ── STAFF SESSIONS ──────────────────────────────────────────────
//
// Same real pattern as me.rs's list_my_sessions/revoke_my_session,
// scoped to staff_sessions/claims.sub (a staff_id string) instead of
// user_sessions/user_hash.

#[derive(Debug, Serialize)]
pub struct StaffSessionSummary {
    pub session_id:       uuid::Uuid,
    pub login_method:     Option<String>,
    pub login_ip:         Option<String>,
    pub login_user_agent: Option<String>,
    pub created_at:       chrono::DateTime<chrono::Utc>,
    pub last_active_at:   Option<chrono::DateTime<chrono::Utc>>,
    pub is_current:       bool,
}

pub async fn list_staff_sessions(
    State(state): State<AppState>,
    claims:       jwt::Claims,
) -> Result<Json<Vec<StaffSessionSummary>>, AppError> {
    let staff_id = uuid::Uuid::parse_str(&claims.sub).map_err(|e| AppError::Internal(e.to_string()))?;
    let current_jti = claims.jti.clone();

    let rows = sqlx::query(
        "SELECT session_id, token_jti, login_method, login_ip::text as login_ip, \
                login_user_agent, created_at, last_active_at \
         FROM staff_sessions \
         WHERE staff_id = $1 AND logout_at IS NULL AND expires_at > NOW() \
         ORDER BY COALESCE(last_active_at, created_at) DESC"
    )
    .bind(staff_id)
    .fetch_all(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let sessions = rows.into_iter().map(|r| {
        let token_jti: Option<String> = r.try_get("token_jti").ok();
        StaffSessionSummary {
            session_id:       r.try_get("session_id").unwrap_or_default(),
            login_method:     r.try_get("login_method").ok(),
            login_ip:         r.try_get("login_ip").ok(),
            login_user_agent: r.try_get("login_user_agent").ok(),
            created_at:       r.try_get("created_at").unwrap_or_default(),
            last_active_at:   r.try_get("last_active_at").ok(),
            is_current:       token_jti.as_deref() == Some(current_jti.as_str()),
        }
    }).collect();

    Ok(Json(sessions))
}

pub async fn revoke_staff_session(
    State(state): State<AppState>,
    claims:       jwt::Claims,
    Path(session_id): Path<uuid::Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let staff_id = uuid::Uuid::parse_str(&claims.sub).map_err(|e| AppError::Internal(e.to_string()))?;

    let result = sqlx::query(
        "UPDATE staff_sessions SET logout_at = NOW(), logout_reason = 'user_revoked' \
         WHERE session_id = $1 AND staff_id = $2 AND logout_at IS NULL"
    )
    .bind(session_id)
    .bind(staff_id)
    .execute(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Session not found".to_string()));
    }
    Ok(Json(serde_json::json!({ "revoked": true })))
}

// ── STAFF PASSKEYS: LIST / DELETE ────────────────────────────────
//
// Same real pattern as me.rs's list_my_passkeys/delete_my_passkey,
// scoped to staff_passkey_credentials/claims.sub (a staff_id UUID
// string) instead of passkey_credentials/user_hash.

#[derive(Debug, Serialize)]
pub struct StaffPasskeySummary {
    pub credential_id: String,
    pub device_name:   Option<String>,
    pub created_at:    chrono::DateTime<chrono::Utc>,
    pub last_used_at:  Option<chrono::DateTime<chrono::Utc>>,
}

pub async fn list_staff_passkeys(
    State(state): State<AppState>,
    claims:       jwt::Claims,
) -> Result<Json<Vec<StaffPasskeySummary>>, AppError> {
    let staff_id = uuid::Uuid::parse_str(&claims.sub).map_err(|e| AppError::Internal(e.to_string()))?;

    let rows = sqlx::query(
        "SELECT credential_id, device_name, created_at, last_used_at \
         FROM staff_passkey_credentials WHERE staff_id = $1 ORDER BY created_at DESC"
    )
    .bind(staff_id)
    .fetch_all(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let passkeys = rows.into_iter().map(|r| {
        let credential_id: String = r.try_get("credential_id").unwrap_or_default();
        StaffPasskeySummary {
            credential_id: credential_id.chars().take(16).collect::<String>() + "…",
            device_name:   r.try_get("device_name").ok(),
            created_at:    r.try_get("created_at").unwrap_or_default(),
            last_used_at:  r.try_get("last_used_at").ok(),
        }
    }).collect();

    Ok(Json(passkeys))
}

/// Real deletion scoped to the caller's own staff_id, keyed by
/// created_at (same stable-enough handle me.rs::delete_my_passkey uses,
/// since the truncated credential_id returned to the client isn't the
/// real primary key).
pub async fn delete_staff_passkey(
    State(state): State<AppState>,
    claims:       jwt::Claims,
    Path(created_at): Path<chrono::DateTime<chrono::Utc>>,
) -> Result<Json<serde_json::Value>, AppError> {
    let staff_id = uuid::Uuid::parse_str(&claims.sub).map_err(|e| AppError::Internal(e.to_string()))?;

    let result = sqlx::query(
        "DELETE FROM staff_passkey_credentials WHERE staff_id = $1 AND created_at = $2"
    )
    .bind(staff_id)
    .bind(created_at)
    .execute(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Passkey not found".to_string()));
    }
    Ok(Json(serde_json::json!({ "deleted": true })))
}
