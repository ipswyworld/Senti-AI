use std::sync::Arc;
use serde::{Serialize, de::DeserializeOwned};
use deadpool_redis::Pool;

/// Generic Redis cache with type-safe get/set.
/// Fails open — cache miss returns None, never errors the request.
pub struct RedisCache {
    redis: Arc<Pool>,
}

impl RedisCache {
    pub fn new(redis: Arc<Pool>) -> Self {
        Self { redis }
    }

    pub async fn get<T: DeserializeOwned>(&self, key: &str) -> Option<T> {
        let mut conn = self.redis.get().await.ok()?;
        let raw: Option<String> = deadpool_redis::redis::cmd("GET")
            .arg(key)
            .query_async(&mut conn)
            .await
            .ok()?;
        raw.and_then(|s| serde_json::from_str(&s).ok())
    }

    pub async fn set<T: Serialize>(&self, key: &str, value: &T, ttl_secs: u64) {
        let Ok(json) = serde_json::to_string(value) else { return };
        let Ok(mut conn) = self.redis.get().await else { return };
        let _: Result<(), _> = deadpool_redis::redis::cmd("SETEX")
            .arg(key)
            .arg(ttl_secs)
            .arg(json)
            .query_async(&mut conn)
            .await;
    }

    pub async fn invalidate(&self, key: &str) {
        let Ok(mut conn) = self.redis.get().await else { return };
        let _: Result<(), _> = deadpool_redis::redis::cmd("DEL")
            .arg(key)
            .query_async(&mut conn)
            .await;
    }

    pub async fn invalidate_prefix(&self, prefix: &str) {
        let Ok(mut conn) = self.redis.get().await else { return };
        let keys: Vec<String> = deadpool_redis::redis::cmd("KEYS")
            .arg(format!("{}*", prefix))
            .query_async(&mut conn)
            .await
            .unwrap_or_default();

        for key in keys {
            let _: Result<(), _> = deadpool_redis::redis::cmd("DEL")
                .arg(&key)
                .query_async(&mut conn)
                .await;
        }
    }
}

// ── CACHE KEYS ────────────────────────────────────────────────

pub fn capability_key(tenant_id: &str) -> String {
    format!("senti:cache:caps:{}", tenant_id)
}

pub fn policy_key(tenant_id: &str) -> String {
    format!("senti:cache:policy:{}", tenant_id)
}

pub fn profile_key(user_hash: &str) -> String {
    format!("senti:cache:profile:{}", user_hash)
}

pub fn fx_rates_key() -> String {
    "senti:cache:fx_rates".to_string()
}

pub fn thread_summary_key(thread_id: uuid::Uuid) -> String {
    format!("senti:cache:thread_summary:{}", thread_id)
}

// Real gap closed: Control Centre's Dashboard/ServiceHealth pages poll
// every 15-60s straight into Postgres (Dashboard.tsx) and, worse,
// sequentially HTTP-health-check 13 services with a 3s timeout each
// (ServiceHealth.tsx's backing get_system_health) - every connected
// admin re-triggers all of that on every poll tick. Same cache-aside
// pattern already proven for portal_config/marketplace listings, TTL
// short enough that the dashboard still feels live.
pub fn admin_dashboard_key() -> String {
    "senti:cache:admin:dashboard".to_string()
}

pub fn admin_system_health_key() -> String {
    "senti:cache:admin:system_health".to_string()
}

// Track A4 real gap closed: /api/v2/markets/prices/:symbol
// (handlers/markets.rs's proxy_prices) previously hit the Python markets
// engine on every single call, even for the same symbol requested
// repeatedly seconds apart by many concurrent chat/dashboard users. Same
// short-TTL cache-aside pattern already proven for the admin
// dashboard/health endpoints above — a quote is only ever "fresh" for a
// few seconds anyway, so a short TTL here trades a small staleness
// window for a large reduction in load on the markets engine.
pub fn market_quote_key(symbol: &str) -> String {
    format!("senti:cache:market_quote:{}", symbol)
}

// ── TTL CONSTANTS ─────────────────────────────────────────────
pub const CAPABILITY_TTL:     u64 = 3600;   // 1 hour
pub const POLICY_TTL:         u64 = 1800;   // 30 minutes
pub const PROFILE_TTL:        u64 = 900;    // 15 minutes
pub const FX_RATES_TTL:       u64 = 300;    // 5 minutes
pub const THREAD_SUMMARY_TTL: u64 = 600;    // 10 minutes
pub const ADMIN_DASHBOARD_TTL:     u64 = 15; // seconds
pub const ADMIN_SYSTEM_HEALTH_TTL: u64 = 20; // seconds
pub const MARKET_QUOTE_TTL:        u64 = 10; // seconds — quotes go stale fast
