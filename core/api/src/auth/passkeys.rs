use webauthn_rs::prelude::*;
use webauthn_rs::WebauthnBuilder;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use once_cell::sync::Lazy;
use url::Url;
use crate::error::AppError;
use base64::Engine;

// ── WEBAUTHN INSTANCE ─────────────────────────────────────────

pub fn build_webauthn(rp_id: &str, origin: &str) -> Result<Webauthn, AppError> {
    let origin_url = Url::parse(origin)
        .map_err(|e| AppError::Internal(format!("Invalid origin URL: {}", e)))?;

    WebauthnBuilder::new(rp_id, &origin_url)
        .map_err(|e| AppError::Internal(format!("WebAuthn build error: {}", e)))?
        .rp_name("Senti AI")
        .build()
        .map_err(|e| AppError::Internal(format!("WebAuthn config error: {}", e)))
}

// ── REDIS KEYS FOR STATE ─────────────────────────────────────

const REG_STATE_PREFIX:  &str = "senti:webauthn:reg:";
const AUTH_STATE_PREFIX: &str = "senti:webauthn:auth:";
const STATE_TTL_SECS:    u64  = 300; // 5 minutes

// ── REGISTRATION ─────────────────────────────────────────────

/// Start passkey registration.
/// Returns challenge JSON to send to browser.
/// Stores registration state in Redis.
pub async fn start_registration(
    webauthn:  &Webauthn,
    user_hash: &str,
    user_name: &str,
    redis:     &Arc<deadpool_redis::Pool>,
) -> Result<serde_json::Value, AppError> {
    // user_unique_id must be stable per user
    let user_unique_id: Vec<u8> = hex::decode(user_hash).unwrap_or_else(|_| {
        user_hash.as_bytes().to_vec()
    });

    let (ccr, reg_state) = webauthn
        .start_passkey_registration(
            Uuid::from_slice(&user_unique_id[..16]).unwrap_or_else(|_| Uuid::new_v4()),
            user_name,
            user_name,
            None,
        )
        .map_err(|e| AppError::Internal(format!("WebAuthn reg start error: {}", e)))?;

    // Store state in Redis
    let state_json = serde_json::to_string(&reg_state)
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let key      = format!("{}{}", REG_STATE_PREFIX, user_hash);
    let mut conn = redis.get().await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    deadpool_redis::redis::cmd("SETEX")
        .arg(&key)
        .arg(STATE_TTL_SECS)
        .arg(&state_json)
        .query_async::<_, ()>(&mut conn)
        .await
        .map_err(|e| AppError::Internal(format!("State store failed: {}", e)))?;

    // Return challenge to client
    serde_json::to_value(&ccr)
        .map_err(|e| AppError::Internal(e.to_string()))
}

/// Complete passkey registration.
/// Validates the credential and returns Passkey for storage.
pub async fn finish_registration(
    webauthn:  &Webauthn,
    user_hash: &str,
    reg_data:  serde_json::Value,
    redis:     &Arc<deadpool_redis::Pool>,
) -> Result<Passkey, AppError> {
    // Load state from Redis
    let key      = format!("{}{}", REG_STATE_PREFIX, user_hash);
    let mut conn = redis.get().await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let state_raw: Option<String> = deadpool_redis::redis::cmd("GET")
        .arg(&key)
        .query_async(&mut conn)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let state_json = state_raw.ok_or_else(|| AppError::Auth(
        "Registration session expired. Please start registration again.".to_string()
    ))?;

    let reg_state: PasskeyRegistration = serde_json::from_str(&state_json)
        .map_err(|e| AppError::Internal(format!("State parse error: {}", e)))?;

    // Delete state (one-time use)
    let _: () = deadpool_redis::redis::cmd("DEL")
        .arg(&key)
        .query_async(&mut conn)
        .await
        .unwrap_or(());

    // Parse client registration response
    let reg_response: RegisterPublicKeyCredential = serde_json::from_value(reg_data)
        .map_err(|e| AppError::Auth(format!("Invalid registration data: {}", e)))?;

    // Verify and create passkey
    let passkey = webauthn
        .finish_passkey_registration(&reg_response, &reg_state)
        .map_err(|e| AppError::Auth(format!("Registration verification failed: {}", e)))?;

    Ok(passkey)
}

// ── AUTHENTICATION ────────────────────────────────────────────

/// Start passkey authentication.
/// Returns challenge JSON to send to browser.
pub async fn start_authentication(
    webauthn:   &Webauthn,
    user_hash:  &str,
    passkeys:   &[Passkey],
    redis:      &Arc<deadpool_redis::Pool>,
) -> Result<serde_json::Value, AppError> {
    if passkeys.is_empty() {
        return Err(AppError::Auth(
            "No passkeys registered for this account.".to_string()
        ));
    }

    let (rcr, auth_state) = webauthn
        .start_passkey_authentication(passkeys)
        .map_err(|e| AppError::Internal(format!("WebAuthn auth start error: {}", e)))?;

    // Store state in Redis
    let state_json = serde_json::to_string(&auth_state)
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let key      = format!("{}{}", AUTH_STATE_PREFIX, user_hash);
    let mut conn = redis.get().await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    deadpool_redis::redis::cmd("SETEX")
        .arg(&key)
        .arg(STATE_TTL_SECS)
        .arg(&state_json)
        .query_async::<_, ()>(&mut conn)
        .await
        .map_err(|e| AppError::Internal(format!("State store failed: {}", e)))?;

    serde_json::to_value(&rcr)
        .map_err(|e| AppError::Internal(e.to_string()))
}

/// Complete passkey authentication.
/// Returns the credential_id that authenticated (for update counter).
pub async fn finish_authentication(
    webauthn:    &Webauthn,
    user_hash:   &str,
    auth_data:   serde_json::Value,
    passkeys:    &mut Vec<Passkey>,
    redis:       &Arc<deadpool_redis::Pool>,
) -> Result<String, AppError> {
    // Load state from Redis
    let key      = format!("{}{}", AUTH_STATE_PREFIX, user_hash);
    let mut conn = redis.get().await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let state_raw: Option<String> = deadpool_redis::redis::cmd("GET")
        .arg(&key)
        .query_async(&mut conn)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let state_json = state_raw.ok_or_else(|| AppError::Auth(
        "Authentication session expired. Please try again.".to_string()
    ))?;

    let auth_state: PasskeyAuthentication = serde_json::from_str(&state_json)
        .map_err(|e| AppError::Internal(format!("State parse error: {}", e)))?;

    // Delete state (one-time use)
    let _: () = deadpool_redis::redis::cmd("DEL")
        .arg(&key)
        .query_async(&mut conn)
        .await
        .unwrap_or(());

    let auth_response: PublicKeyCredential = serde_json::from_value(auth_data)
        .map_err(|e| AppError::Auth(format!("Invalid authentication data: {}", e)))?;

    // Verify authentication
    let auth_result = webauthn
        .finish_passkey_authentication(&auth_response, &auth_state)
        .map_err(|e| AppError::Auth(format!("Authentication failed: {}", e)))?;

    // Update passkey counter (prevents replay attacks)
    passkeys.iter_mut().for_each(|pk| { pk.update_credential(&auth_result); });

    let cred_id = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(auth_result.cred_id());
    Ok(cred_id)
}

// ── DB HELPERS ───────────────────────────────────────────────

/// Serialize passkey for DB storage
pub fn serialize_passkey(passkey: &Passkey) -> Result<String, AppError> {
    serde_json::to_string(passkey)
        .map_err(|e| AppError::Internal(format!("Passkey serialize error: {}", e)))
}

/// Deserialize passkey from DB
pub fn deserialize_passkey(json: &str) -> Result<Passkey, AppError> {
    serde_json::from_str(json)
        .map_err(|e| AppError::Auth(format!("Passkey deserialize error: {}", e)))
}

// ── LEGACY STUB (kept for reference) ─────────────────────────
// Phase 5 stub types no longer needed — webauthn-rs provides them.

use uuid::Uuid;
