use sqlx::PgPool;
use uuid::Uuid;
use crate::error::AppError;
use crate::security::hashing::hash_pii;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ChannelIdentity {
    pub user_hash:    String,
    pub channel_type: ChannelType,
    pub channel_id:   String,
    pub verified:     bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum ChannelType {
    Telegram,
    WhatsApp,
    SMS,
    Email,
    Push,
    Web,
    API,
}

impl ChannelType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Telegram  => "telegram",
            Self::WhatsApp  => "whatsapp",
            Self::SMS       => "sms",
            Self::Email     => "email",
            Self::Push      => "push",
            Self::Web       => "web",
            Self::API       => "api",
        }
    }
}

/// Find user_hash from a channel identity.
/// Telegram chat_id → user_hash.
/// WhatsApp phone → user_hash.
pub async fn lookup_user(
    channel_type: &str,
    channel_id:   &str,
    pg:           &PgPool,
) -> Option<String> {
    sqlx::query_scalar!(
        "SELECT user_hash FROM channel_identities
         WHERE channel_type = $1 AND channel_id = $2 AND verified = TRUE",
        channel_type,
        channel_id,
    )
    .fetch_optional(pg)
    .await
    .ok()
    .flatten()
}

/// Register a new channel identity for a user.
pub async fn register_channel(
    user_hash:    &str,
    channel_type: &str,
    channel_id:   &str,
    pg:           &PgPool,
) -> Result<(), AppError> {
    sqlx::query!(
        r#"INSERT INTO channel_identities
           (user_hash, channel_type, channel_id, verified)
           VALUES ($1, $2, $3, FALSE)
           ON CONFLICT (channel_type, channel_id)
           DO UPDATE SET user_hash = $1, last_used_at = NOW()"#,
        user_hash,
        channel_type,
        channel_id,
    )
    .execute(pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(())
}

/// Mark channel identity as verified.
pub async fn verify_channel(
    channel_type: &str,
    channel_id:   &str,
    pg:           &PgPool,
) -> Result<(), AppError> {
    sqlx::query!(
        "UPDATE channel_identities SET verified = TRUE, last_used_at = NOW()
         WHERE channel_type = $1 AND channel_id = $2",
        channel_type,
        channel_id,
    )
    .execute(pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(())
}
