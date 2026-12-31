use std::sync::Arc;
use dashmap::DashMap;
use once_cell::sync::Lazy;
use senti_chronos::Chronos;

/// Limits per tier (requests per minute)
const PERSONAL_LIMIT:      u32 = 30;
const BUSINESS_LIMIT:      u32 = 100;
const INSTITUTIONAL_LIMIT: u32 = 200;
const WINDOW_SECS:         u64 = 60;
const REDIS_TTL_SECS:      u64 = 70;  // slightly longer than window

/// In-process fallback when Redis is unavailable
static FALLBACK: Lazy<DashMap<String, (u32, u64)>> = Lazy::new(DashMap::new);

/// RATE_LIMIT_MULTIPLIER raises every limit so a security scan or load test reaches the handlers instead of 429s.
/// Ignored in production.
pub fn multiplier() -> u32 {
    static MULTIPLIER: Lazy<u32> = Lazy::new(|| {
        let production = std::env::var("APP_ENV").is_ok_and(|e| e == "production");
        let wanted = std::env::var("RATE_LIMIT_MULTIPLIER").ok().and_then(|v| v.trim().parse().ok());
        if production { 1 } else { wanted.unwrap_or(1).max(1) }
    });
    *MULTIPLIER
}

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
    check_scoped(user_hash, tier, None, redis).await
}

/// Real gap closed (task #211): branch-aware rate limiting. Same exact
/// logic as `check` above (kept as a thin wrapper for every pre-existing
/// caller that has no branch context) but folds `branch_id` into the
/// bucket key when the caller has one, so one noisy branch can't exhaust
/// the rate budget of every other branch under the same tenant/staff
/// pool — without this, all branches of the same tenant would still
/// share a single `senti:rl:{user_hash}:{window}` bucket keyed only on
/// the caller's own user_hash, which for a shared/service-style staff
/// account effectively means one branch's traffic could starve another.
pub async fn check_scoped(
    user_hash: &str,
    tier:      &str,
    branch_id: Option<&str>,
    redis:     &Arc<deadpool_redis::Pool>,
) -> RateLimitResult {
    let limit = match tier {
        // Staff work in the Control Centre, whose dashboards make many calls per page.
        "institutional" | "staff" => INSTITUTIONAL_LIMIT,
        "business"      => BUSINESS_LIMIT,
        _               => PERSONAL_LIMIT,
    }.saturating_mul(multiplier());

    let window = current_window();
    let key    = match branch_id {
        Some(b) => format!("senti:rl:{}:branch:{}:{}", user_hash, b, window),
        None    => format!("senti:rl:{}:{}", user_hash, window),
    };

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
    let now = Chronos.utc_now().timestamp() as u64;
    now / WINDOW_SECS
}
