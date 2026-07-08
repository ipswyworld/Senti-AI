use jsonwebtoken::{encode, decode, Header, Validation, EncodingKey, DecodingKey, errors::Error as JwtError};
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use crate::error::AppError;

/// Expiry by tier
const PERSONAL_EXPIRY_SECS:      i64 = 86_400;    // 24h
const BUSINESS_EXPIRY_SECS:      i64 = 28_800;    // 8h
const INSTITUTIONAL_EXPIRY_SECS: i64 = 14_400;    // 4h

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub:        String,          // user_hash
    pub tier:       String,          // personal | business | institutional
    pub mode:       String,          // same as tier unless elevated
    pub tenant_id:  Option<String>,
    pub exp:        i64,
    pub iat:        i64,
    pub jti:        String,          // unique token id (for revocation)
}

impl Claims {
    pub fn new_personal(user_hash: &str) -> Self {
        let now = senti_chronos::Chronos.utc_now().timestamp();
        Self {
            sub:       user_hash.to_string(),
            tier:      "personal".to_string(),
            mode:      "personal".to_string(),
            tenant_id: None,
            exp:       now + PERSONAL_EXPIRY_SECS,
            iat:       now,
            jti:       uuid::Uuid::new_v4().to_string(),
        }
    }

    pub fn new_business(user_hash: &str, tenant_id: &str) -> Self {
        let now = senti_chronos::Chronos.utc_now().timestamp();
        Self {
            sub:       user_hash.to_string(),
            tier:      "business".to_string(),
            mode:      "business".to_string(),
            tenant_id: Some(tenant_id.to_string()),
            exp:       now + BUSINESS_EXPIRY_SECS,
            iat:       now,
            jti:       uuid::Uuid::new_v4().to_string(),
        }
    }

    pub fn new_institutional(user_hash: &str, tenant_id: &str) -> Self {
        let now = senti_chronos::Chronos.utc_now().timestamp();
        Self {
            sub:       user_hash.to_string(),
            tier:      "institutional".to_string(),
            mode:      "institutional".to_string(),
            tenant_id: Some(tenant_id.to_string()),
            exp:       now + INSTITUTIONAL_EXPIRY_SECS,
            iat:       now,
            jti:       uuid::Uuid::new_v4().to_string(),
        }
    }

    pub fn is_expired(&self) -> bool {
        senti_chronos::Chronos.utc_now().timestamp() > self.exp
    }

    pub fn expires_in_secs(&self) -> i64 {
        let exp_datetime = DateTime::<Utc>::from_timestamp(self.exp, 0)
            .unwrap_or_else(|| senti_chronos::Chronos.utc_now());
        senti_chronos::Chronos.seconds_until(exp_datetime)
    }
}

pub fn sign(claims: &Claims, secret: &str) -> Result<String, AppError> {
    encode(
        &Header::default(),
        claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|e| AppError::Auth(format!("Token sign failed: {}", e)))
}

pub fn verify(token: &str, secret: &str) -> Result<Claims, AppError> {
    let mut validation = Validation::default();
    validation.validate_exp = true;

    decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &validation,
    )
    .map(|data| data.claims)
    .map_err(|e| match e.kind() {
        jsonwebtoken::errors::ErrorKind::ExpiredSignature =>
            AppError::Auth("Token expired".to_string()),
        jsonwebtoken::errors::ErrorKind::InvalidSignature =>
            AppError::Auth("Invalid token signature".to_string()),
        _ =>
            AppError::Auth(format!("Token invalid: {}", e)),
    })
}

pub fn extract_from_header(header_value: &str) -> Option<&str> {
    header_value.strip_prefix("Bearer ")
}
