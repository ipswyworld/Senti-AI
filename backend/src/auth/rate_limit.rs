use dashmap::DashMap;
use once_cell::sync::Lazy;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

/// Limits per tier (requests per minute)
const PERSONAL_LIMIT:      u32 = 30;
const BUSINESS_LIMIT:      u32 = 100;
const INSTITUTIONAL_LIMIT: u32 = 200;
const WINDOW_SECS:         u64 = 60;
const REDIS_TTL_SECS:      u64 = 70;  // slightly longer than window

/// In-process fallback when Redis is unavailable
static FALLBACK: Lazy<DashMap<String, (u32, u64)>> = Lazy::new(DashMap::new);

#[derive(Debug, Clone, PartialEq)]
pub enum RateLimitResult {
    Allowed { remaining: u32 },
    Exceeded { limit: u32, retry_after_secs: u64 },
}

pub async fn check(
    user_hash: &str,
    tier:      &str,
    redis:     &Arc<deadpool_redis::Pool>,
) -> RateLimitResult {
    let limit = match tier {
        "institutional" => INSTITUTIONAL_LIMIT,
        "business"      => BUSINESS_LIMIT,
        _               => PERSONAL_LIMIT,
    };

    let window = current_window();
    let key    = format!("senti:rl:{}:{}", user_hash, window);

    // Try Redis first
    if let Ok(mut conn) = redis.get().await {
        match redis_check(&mut conn, &key, limit).await {
            Ok(result) => return result,
            Err(e)     => {
                tracing::warn!("Rate limit Redis error: {} — using fallback", e);
            }
        }
    }

    // Fallback to in-process DashMap
    fallback_check(&key, limit, window)
}

async fn redis_check(
    conn:  &mut deadpool_redis::Connection,
    key:   &str,
    limit: u32,
) -> Result<RateLimitResult, String> {
    use deadpool_redis::redis::cmd;

    let count: u32 = cmd("INCR")
        .arg(key)
        .query_async(conn)
        .await
        .map_err(|e| e.to_string())?;

    if count == 1 {
        // First request in this window — set TTL
        let _: () = cmd("EXPIRE")
            .arg(key)
            .arg(REDIS_TTL_SECS as i64)
            .query_async(conn)
            .await
            .map_err(|e| e.to_string())?;
    }

    if count > limit {
        Ok(RateLimitResult::Exceeded {
            limit,
            retry_after_secs: WINDOW_SECS,
        })
    } else {
        Ok(RateLimitResult::Allowed {
            remaining: limit.saturating_sub(count),
        })
    }
}

fn fallback_check(key: &str, limit: u32, _window: u64) -> RateLimitResult {
    let mut entry = FALLBACK.entry(key.to_string()).or_insert((0, 0));
    entry.0 += 1;
    let count = entry.0;
    drop(entry);

    // Cleanup old entries periodically (simple eviction)
    if FALLBACK.len() > 10_000 {
        FALLBACK.clear();
    }

    if count > limit {
        RateLimitResult::Exceeded { limit, retry_after_secs: WINDOW_SECS }
    } else {
        RateLimitResult::Allowed { remaining: limit.saturating_sub(count) }
    }
}

fn current_window() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() / WINDOW_SECS)
        .unwrap_or(0)
}
