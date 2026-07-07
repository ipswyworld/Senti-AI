use std::sync::Arc;
use chrono::{DateTime, Utc};
use crate::error::AppError;

const REVOKED_PREFIX: &str = "senti:revoked:";

/// Add a token's jti to the Redis revocation list.
/// Called on logout and account disable.
/// TTL = remaining token lifetime.
pub async fn revoke(
    jti:   &str,
    exp:   i64,
    redis: &Arc<deadpool_redis::Pool>,
) -> Result<(), AppError> {
    let exp_datetime = DateTime::<Utc>::from_timestamp(exp, 0)
        .unwrap_or_else(|| senti_chronos::Chronos.utc_now());
    let ttl = senti_chronos::Chronos.seconds_until(exp_datetime).max(0);
    if ttl == 0 {
        return Ok(()); // Already expired — nothing to revoke
    }

    let key = format!("{}{}", REVOKED_PREFIX, jti);
    let mut conn = redis.get().await
        .map_err(|e| AppError::Internal(format!("Redis unavailable: {}", e)))?;

    deadpool_redis::redis::cmd("SETEX")
        .arg(&key)
        .arg(ttl)
        .arg("1")
        .query_async::<_, ()>(&mut conn)
        .await
        .map_err(|e| AppError::Internal(format!("Revocation write failed: {}", e)))?;

    tracing::info!("Token revoked: jti={}", &jti[..8.min(jti.len())]);
    Ok(())
}

/// Check if a token's jti has been revoked.
/// Returns false if Redis is unavailable (fail-open for availability).
/// This is intentional: revocation is a best-effort security layer.
/// The primary expiry on the JWT itself is the hard boundary.
pub async fn is_revoked(
    jti:   &str,
    redis: &Arc<deadpool_redis::Pool>,
) -> bool {
    let key = format!("{}{}", REVOKED_PREFIX, jti);

    let mut conn = match redis.get().await {
        Ok(c) => c,
        Err(e) => {
            tracing::error!("Redis unavailable for revocation check — failing closed: {:?}", e);
            return true; // Block access (fail closed)
        }
    };

    let exists: i32 = deadpool_redis::redis::cmd("EXISTS")
        .arg(&key)
        .query_async(&mut conn)
        .await
        .unwrap_or(0);

    exists > 0
}

/// Revoke all tokens for a user by storing their user_hash.
/// Used when account is disabled or password changes.
/// New tokens check: is user account disabled?
pub async fn revoke_all_user_tokens(
    user_hash: &str,
    redis:     &Arc<deadpool_redis::Pool>,
) -> Result<(), AppError> {
    let key = format!("senti:user_revoked:{}", user_hash);
    let mut conn = redis.get().await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    // Store with 25h TTL (max token lifetime + buffer)
    deadpool_redis::redis::cmd("SETEX")
        .arg(&key)
        .arg(90_000i64)
        .arg(senti_chronos::Chronos.utc_now().timestamp().to_string())
        .query_async::<_, ()>(&mut conn)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    tracing::info!("All tokens revoked for user: {}...", &user_hash[..8]);
    Ok(())
}

pub async fn is_user_globally_revoked(
    user_hash:  &str,
    token_iat:  i64,
    redis:      &Arc<deadpool_redis::Pool>,
) -> bool {
    let key = format!("senti:user_revoked:{}", user_hash);
    let mut conn = match redis.get().await {
        Ok(c) => c,
        Err(e) => {
            tracing::error!("Redis unavailable for global user revocation check — failing closed: {:?}", e);
            return true; // Block access (fail closed)
        }
    };

    let revoke_time: Option<String> = deadpool_redis::redis::cmd("GET")
        .arg(&key)
        .query_async(&mut conn)
        .await
        .unwrap_or(None);

    match revoke_time {
        Some(ts) => ts.parse::<i64>()
            .map(|t| token_iat < t)  // issued before revocation
            .unwrap_or(false),
        None => false,
    }
}
