use serde::{Deserialize, Serialize};
use chrono::Utc;
use uuid::Uuid;
use std::sync::Arc;
use sqlx::Row;
use crate::error::AppError;
use crate::auth::jwt;

const STEP_UP_TTL_SECS:    i64  = 300;  // 5 minutes
const CHALLENGE_PREFIX:    &str = "senti:stepup:";
const CHALLENGE_TTL_SECS:  u64  = 120;  // 2 minutes to complete challenge

/// Returned to client when step-up is required
#[derive(Debug, Serialize)]
pub struct StepUpRequired {
    pub challenge_id:  String,
    pub challenge:     String,  // JSON representation of RequestCredentialOptions
    pub expires_in:    u64,
    pub reason:        String,
    pub required_for:  String,  // capability or action that triggered this
}

/// Client sends this to complete step-up
#[derive(Debug, Deserialize)]
pub struct StepUpVerifyRequest {
    pub challenge_id:  String,
    pub auth_data:     serde_json::Value, // FIDO2 PublicKeyCredential assertion
}

/// Issued after successful step-up verification
#[derive(Debug, Serialize)]
pub struct StepUpToken {
    pub token:      String,
    pub expires_in: i64,
}

/// JWT claims for step-up tokens
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StepUpClaims {
    pub sub:          String,   // user_hash (same as primary JWT)
    pub step_up:      bool,     // always true
    pub step_up_cap:  Option<String>,
    pub exp:          i64,
    pub iat:          i64,
    pub jti:          String,
}

/// Create a step-up challenge.
/// Called when a capability requires step-up and user hasn't done it.
pub async fn create_challenge(
    user_hash:    &str,
    required_for: &str,
    reason:       &str,
    redis:        &Arc<deadpool_redis::Pool>,
    pg:           &sqlx::PgPool,
    webauthn:     &webauthn_rs::prelude::Webauthn,
) -> Result<StepUpRequired, AppError> {
    // Load user's passkeys
    let rows = sqlx::query(
        r#"SELECT public_key FROM passkey_credentials WHERE user_hash = $1"#
    )
    .bind(user_hash)
    .fetch_all(pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let passkeys: Vec<webauthn_rs::prelude::Passkey> = rows.iter()
        .filter_map(|r| {
            let pk_str: String = r.try_get("public_key").ok()?;
            crate::auth::passkeys::deserialize_passkey(&pk_str).ok()
        })
        .collect();

    if passkeys.is_empty() {
        return Err(AppError::Auth("No passkeys registered for this account. Cannot initiate step-up.".to_string()));
    }

    // Start WebAuthn authentication (re-authenticating using registered passkeys)
    let (rcr, auth_state) = webauthn
        .start_passkey_authentication(&passkeys)
        .map_err(|e| AppError::Internal(format!("WebAuthn step-up start error: {}", e)))?;

    let challenge_id = Uuid::new_v4().to_string();

    // Store challenge in Redis
    let key       = format!("{}{}", CHALLENGE_PREFIX, challenge_id);
    let state_val = serde_json::to_string(&serde_json::json!({
        "user_hash":    user_hash,
        "required_for": required_for,
        "auth_state":   auth_state,
        "created_at":   senti_chronos::Chronos.utc_now().timestamp(),
    })).map_err(|e| AppError::Internal(e.to_string()))?;

    let mut conn = redis.get().await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    deadpool_redis::redis::cmd("SETEX")
        .arg(&key)
        .arg(CHALLENGE_TTL_SECS)
        .arg(&state_val)
        .query_async::<_, ()>(&mut conn)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let challenge_json = serde_json::to_value(&rcr)
        .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(StepUpRequired {
        challenge_id,
        challenge: serde_json::to_string(&challenge_json).unwrap_or_default(),
        expires_in: CHALLENGE_TTL_SECS,
        reason: reason.to_string(),
        required_for: required_for.to_string(),
    })
}

/// Verify a step-up assertion and issue step-up token.
pub async fn verify_and_issue(
    req:        &StepUpVerifyRequest,
    user_hash:  &str,
    jwt_secret: &str,
    redis:      &Arc<deadpool_redis::Pool>,
    pg:         &sqlx::PgPool,
    webauthn:   &webauthn_rs::prelude::Webauthn,
) -> Result<StepUpToken, AppError> {
    let key      = format!("{}{}", CHALLENGE_PREFIX, req.challenge_id);
    let mut conn = redis.get().await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let stored: Option<String> = deadpool_redis::redis::cmd("GET")
        .arg(&key)
        .query_async(&mut conn)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let stored_json = stored.ok_or_else(|| AppError::Auth(
        "Step-up challenge expired or not found. Request a new challenge.".to_string()
    ))?;

    let state: serde_json::Value = serde_json::from_str(&stored_json)
        .map_err(|e| AppError::Internal(e.to_string()))?;

    // Verify user matches
    let stored_user = state["user_hash"].as_str().unwrap_or("");
    if stored_user != user_hash {
        return Err(AppError::Auth("Challenge does not belong to this user.".to_string()));
    }

    let required_for = state["required_for"].as_str()
        .unwrap_or("").to_string();

    let auth_state_val = state["auth_state"].clone();
    let auth_state: webauthn_rs::prelude::PasskeyAuthentication = serde_json::from_value(auth_state_val)
        .map_err(|e| AppError::Internal(format!("Invalid auth state structure: {}", e)))?;

    // Load credentials
    let rows = sqlx::query(
        r#"SELECT credential_id, public_key FROM passkey_credentials
           WHERE user_hash = $1"#
    )
    .bind(user_hash)
    .fetch_all(pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let mut passkeys: Vec<webauthn_rs::prelude::Passkey> = rows.iter()
        .filter_map(|r| {
            let pk_str: String = r.try_get("public_key").ok()?;
            crate::auth::passkeys::deserialize_passkey(&pk_str).ok()
        })
        .collect();

    // Parse client credential assertion response
    let auth_response: webauthn_rs::prelude::PublicKeyCredential = serde_json::from_value(req.auth_data.clone())
        .map_err(|e| AppError::Auth(format!("Invalid authentication data: {}", e)))?;

    // Verify cryptographic signature using webauthn-rs
    let auth_result = webauthn
        .finish_passkey_authentication(&auth_response, &auth_state)
        .map_err(|e| AppError::Auth(format!("Cryptographic step-up signature verification failed: {}", e)))?;

    // Update passkey counter
    passkeys.iter_mut().for_each(|pk| { pk.update_credential(&auth_result); });

    // Update stored passkeys in DB
    for (row, pk) in rows.iter().zip(passkeys.iter()) {
        if let Ok(json) = crate::auth::passkeys::serialize_passkey(pk) {
            let row_cred_id: String = row.try_get("credential_id").map_err(|e| AppError::Internal(e.to_string()))?;
            let _ = sqlx::query(
                r#"UPDATE passkey_credentials SET public_key = $1, last_used_at = NOW()
                   WHERE credential_id = $2"#
            )
            .bind(&json)
            .bind(&row_cred_id)
            .execute(pg)
            .await;
        }
    }

    // Delete challenge (one-time use)
    let _: () = deadpool_redis::redis::cmd("DEL")
        .arg(&key)
        .query_async(&mut conn)
        .await
        .unwrap_or(());

    // Issue step-up JWT
    let now    = senti_chronos::Chronos.utc_now().timestamp();
    let claims = StepUpClaims {
        sub:         user_hash.to_string(),
        step_up:     true,
        step_up_cap: Some(required_for),
        exp:         now + STEP_UP_TTL_SECS,
        iat:         now,
        jti:         Uuid::new_v4().to_string(),
    };

    let step_up_secret = format!("{}:step_up", jwt_secret);
    let token = jsonwebtoken::encode(
        &jsonwebtoken::Header::default(),
        &claims,
        &jsonwebtoken::EncodingKey::from_secret(step_up_secret.as_bytes()),
    )
    .map_err(|e| AppError::Internal(format!("Step-up token sign failed: {}", e)))?;

    Ok(StepUpToken {
        token,
        expires_in: STEP_UP_TTL_SECS,
    })
}

/// Verify a step-up token from X-Step-Up-Token header.
/// Returns the claims if valid.
pub fn verify_step_up_token(
    token:      &str,
    jwt_secret: &str,
) -> Result<StepUpClaims, AppError> {
    let step_up_secret = format!("{}:step_up", jwt_secret);
    let mut validation  = jsonwebtoken::Validation::default();
    validation.validate_exp = true;

    jsonwebtoken::decode::<StepUpClaims>(
        token,
        &jsonwebtoken::DecodingKey::from_secret(step_up_secret.as_bytes()),
        &validation,
    )
    .map(|d| d.claims)
    .map_err(|e| AppError::Auth(format!("Step-up token invalid: {}", e)))
}

