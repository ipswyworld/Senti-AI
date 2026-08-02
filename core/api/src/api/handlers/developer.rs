use axum::{
    extract::{State, Path},
    Json,
};
use serde::{Deserialize, Serialize};
use sha2::{Sha256, Digest};
use rand::distributions::Alphanumeric;
use rand::Rng;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use crate::{AppState, error::AppError, auth::AuthUser};

// ── TYPES ─────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct ApiKeyResponse {
    pub key_id:         Uuid,
    pub key:            Option<String>,   // Only on create
    pub key_prefix:     String,
    pub name:           String,
    pub environment:    String,
    pub permissions:    Vec<String>,
    pub rate_limit_rpm: i32,
    pub rate_limit_rpd: i32,
    pub is_active:      bool,
    pub created_at:     DateTime<Utc>,
    pub last_used_at:   Option<DateTime<Utc>>,
    pub expires_at:     Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct CreateKeyRequest {
    pub name:            String,
    pub environment:     Option<String>,
    pub permissions:     Option<Vec<String>>,
    pub rate_limit_rpm:  Option<i32>,
    pub expires_in_days: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct CreateWebhookRequest {
    pub url:    String,
    pub events: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct WebhookResponse {
    pub endpoint_id:   Uuid,
    pub url:           String,
    pub events:        Vec<String>,
    pub secret:        Option<String>,   // Only on create
    pub is_active:     bool,
    pub failure_count: i32,
    pub last_triggered:Option<DateTime<Utc>>,
    pub created_at:    DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct UsageStats {
    pub total_requests:   i64,
    pub success_rate:     f64,
    pub avg_latency_ms:   f64,
    pub requests_today:   i64,
    pub top_endpoints:    Vec<EndpointStat>,
}

#[derive(Debug, Serialize)]
pub struct EndpointStat {
    pub endpoint: String,
    pub count:    i64,
    pub avg_ms:   f64,
}

// ── HELPERS ───────────────────────────────────────────────────

fn generate_api_key(env: &str) -> (String, String, String) {
    let prefix = if env == "sandbox" { "sk_test" } else { "sk_live" };
    let random: String = rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(32)
        .map(char::from)
        .collect();
    let full_key   = format!("{}_{}", prefix, random);
    let key_prefix = format!("{}_{}", prefix, &random[..8]);
    let mut hasher = Sha256::new();
    hasher.update(full_key.as_bytes());
    let key_hash = format!("{:x}", hasher.finalize());
    (full_key, key_prefix, key_hash)
}

fn generate_webhook_secret() -> String {
    let raw: String = rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(40)
        .map(char::from)
        .collect();
    format!("whsec_{}", raw)
}

// ── HANDLERS ──────────────────────────────────────────────────

pub async fn create_api_key(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<CreateKeyRequest>,
) -> Result<Json<ApiKeyResponse>, AppError> {
    let env   = req.environment.unwrap_or_else(|| "production".to_string());
    let perms = req.permissions.unwrap_or_else(|| vec!["read".to_string()]);
    let rpm   = req.rate_limit_rpm.unwrap_or(60);
    let expires_at = req.expires_in_days.map(|d| senti_chronos::Chronos.utc_now() + chrono::Duration::days(d));
    let (full_key, key_prefix, key_hash) = generate_api_key(&env);

    let key_id: Uuid = sqlx::query_scalar!(
        r#"INSERT INTO api_keys
           (user_hash, tenant_id, key_prefix, key_hash, name, environment, permissions, rate_limit_rpm, expires_at)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) RETURNING key_id"#,
        auth.user_hash, auth.tenant_id, key_prefix, key_hash, req.name, env, &perms, rpm, expires_at,
    ).fetch_one(&state.pg).await
     .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(ApiKeyResponse {
        key_id, key: Some(full_key), key_prefix, name: req.name,
        environment: env, permissions: perms, rate_limit_rpm: rpm,
        rate_limit_rpd: 1000, is_active: true, created_at: senti_chronos::Chronos.utc_now(),
        last_used_at: None, expires_at,
    }))
}

pub async fn list_api_keys(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<Json<Vec<ApiKeyResponse>>, AppError> {
    let rows = sqlx::query!(
        r#"SELECT key_id, key_prefix, name, environment, permissions,
                  rate_limit_rpm, rate_limit_rpd, is_active,
                  created_at, last_used_at, expires_at
           FROM api_keys WHERE user_hash = $1 AND is_active = TRUE
           ORDER BY created_at DESC"#,
        auth.user_hash,
    ).fetch_all(&state.pg).await
     .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| ApiKeyResponse {
        key_id: r.key_id, key: None, key_prefix: r.key_prefix,
        name: r.name, environment: r.environment, permissions: r.permissions,
        rate_limit_rpm: r.rate_limit_rpm, rate_limit_rpd: r.rate_limit_rpd,
        is_active: r.is_active, created_at: r.created_at,
        last_used_at: r.last_used_at, expires_at: r.expires_at,
    }).collect()))
}

pub async fn revoke_api_key(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(key_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let row = sqlx::query!(
        "UPDATE api_keys SET is_active = FALSE, revoked_at = NOW()
         WHERE key_id = $1 AND user_hash = $2
         RETURNING key_hash",
        key_id, auth.user_hash,
    ).fetch_optional(&state.pg).await
     .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    if let Some(r) = row {
        let cache_key = format!("apikey:{}", &r.key_hash[..24]);
        if let Ok(mut conn) = state.redis.get().await {
            let _: () = deadpool_redis::redis::cmd("DEL")
                .arg(&cache_key)
                .query_async::<_, ()>(&mut conn).await
                .unwrap_or(());
        }
    }

    Ok(Json(serde_json::json!({"revoked": true, "key_id": key_id})))
}

/// Called by middleware — validates API key, returns
/// (user_hash, tenant_id, tier, key_id, rate_limit_rpm, rate_limit_rpd).
/// Rate-limit fields are real gap #324: `rate_limit_rpm`/`rate_limit_rpd`
/// were stored on every key at creation time (`create_api_key` above) but
/// grep confirmed nothing anywhere ever read them back — every key had an
/// advertised limit with zero enforcement. Returning them here lets the
/// caller (`auth/extractor.rs`) enforce via `enforce_api_key_rate_limit`
/// below.
pub async fn validate_api_key(
    key: &str,
    pg:  &sqlx::PgPool,
    redis: &deadpool_redis::Pool,
) -> Option<(String, Option<String>, String, uuid::Uuid, i32, i32)> {
    let mut hasher = Sha256::new();
    hasher.update(key.as_bytes());
    let key_hash = format!("{:x}", hasher.finalize());
    let cache_key = format!("apikey:{}", &key_hash[..24]);

    // Redis fast path
    if let Ok(mut conn) = redis.get().await {
        if let Ok(cached) = deadpool_redis::redis::cmd("GET")
            .arg(&cache_key)
            .query_async::<_, Option<String>>(&mut conn).await {
            if let Some(cached_str) = cached {
                let parts: Vec<&str> = cached_str.split(':').collect::<Vec<&str>>();
                if parts.len() == 6 {
                    if let Ok(key_id) = Uuid::parse_str(parts[3]) {
                        let user_hash = parts[0].to_string();
                        let tenant_id = if parts[1].is_empty() { None } else { Some(parts[1].to_string()) };
                        let tier = parts[2].to_string();
                        let rpm = parts[4].parse().unwrap_or(60);
                        let rpd = parts[5].parse().unwrap_or(1000);
                        return Some((user_hash, tenant_id, tier, key_id, rpm, rpd));
                    }
                }
            }
        }
    }

    let row = sqlx::query!(
        r#"UPDATE api_keys
           SET last_used_at = NOW()
           FROM users
           WHERE api_keys.user_hash = users.user_hash
             AND api_keys.key_hash = $1
             AND api_keys.is_active = TRUE
             AND (api_keys.expires_at IS NULL OR api_keys.expires_at > NOW())
           RETURNING api_keys.key_id, api_keys.user_hash, api_keys.tenant_id,
                     api_keys.rate_limit_rpm, api_keys.rate_limit_rpd, users.tier"#,
        key_hash,
    ).fetch_optional(pg).await.ok().flatten()?;

    let key_id    = row.key_id;
    let user_hash = row.user_hash;
    let tenant_id = row.tenant_id;
    let tier      = row.tier;
    let rpm       = row.rate_limit_rpm;
    let rpd       = row.rate_limit_rpd;

    // Cache 5 min
    if let Ok(mut conn) = redis.get().await {
        let cache_val = format!("{}:{}:{}:{}:{}:{}", user_hash, tenant_id.as_deref().unwrap_or(""), tier, key_id, rpm, rpd);
        let _: () = deadpool_redis::redis::cmd("SETEX")
            .arg(&cache_key).arg(300).arg(&cache_val)
            .query_async::<_, ()>(&mut conn).await.unwrap_or(());
    }
    Some((user_hash, tenant_id, tier, key_id, rpm, rpd))
}

/// Real gap #324: enforces the per-key `rate_limit_rpm`/`rate_limit_rpd`
/// that were previously stored and displayed but never checked. Uses
/// Redis `INCR` + `EXPIRE` fixed-window counters, keyed per key_id per
/// minute/day bucket — the same "cheap, real, no new infra" approach as
/// the rest of this codebase's Redis usage (cache-aside, session locks).
/// Fails OPEN on Redis unavailability (consistent with this codebase's
/// established fail-open discipline for non-security-critical checks —
/// unlike the malware scanner or IP-block middleware, a rate limit is a
/// fairness control, not a security boundary, so an outage here should
/// degrade to "unlimited," not "every API caller locked out").
pub async fn enforce_api_key_rate_limit(
    key_id: uuid::Uuid,
    rpm: i32,
    rpd: i32,
    redis: &deadpool_redis::Pool,
) -> Result<(), AppError> {
    let Ok(mut conn) = redis.get().await else { return Ok(()) };

    let now = senti_chronos::Chronos.utc_now();
    let minute_bucket = now.format("%Y%m%d%H%M").to_string();
    let day_bucket     = now.format("%Y%m%d").to_string();

    let minute_key = format!("apikey_rl:{}:m:{}", key_id, minute_bucket);
    let day_key     = format!("apikey_rl:{}:d:{}", key_id, day_bucket);

    let minute_count: i64 = deadpool_redis::redis::cmd("INCR")
        .arg(&minute_key).query_async(&mut conn).await.unwrap_or(0);
    if minute_count == 1 {
        let _: Result<(), _> = deadpool_redis::redis::cmd("EXPIRE").arg(&minute_key).arg(90).query_async(&mut conn).await;
    }

    let day_count: i64 = deadpool_redis::redis::cmd("INCR")
        .arg(&day_key).query_async(&mut conn).await.unwrap_or(0);
    if day_count == 1 {
        let _: Result<(), _> = deadpool_redis::redis::cmd("EXPIRE").arg(&day_key).arg(90_000).query_async(&mut conn).await;
    }

    if minute_count > rpm as i64 {
        return Err(AppError::RateLimited(format!(
            "Rate limit exceeded: {} requests/minute (limit {})", minute_count, rpm
        )));
    }
    if day_count > rpd as i64 {
        return Err(AppError::RateLimited(format!(
            "Daily rate limit exceeded: {} requests/day (limit {})", day_count, rpd
        )));
    }
    Ok(())
}

// ── WEBHOOK ENDPOINTS ─────────────────────────────────────────

pub async fn create_webhook(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<CreateWebhookRequest>,
) -> Result<Json<WebhookResponse>, AppError> {
    let secret = generate_webhook_secret();

    let endpoint_id: Uuid = sqlx::query_scalar!(
        r#"INSERT INTO webhook_endpoints (user_hash, tenant_id, url, secret, events)
           VALUES ($1, $2, $3, $4, $5) RETURNING endpoint_id"#,
        auth.user_hash, auth.tenant_id, req.url, secret, &req.events,
    ).fetch_one(&state.pg).await
     .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(WebhookResponse {
        endpoint_id, url: req.url, events: req.events,
        secret: Some(secret),  // Only shown once
        is_active: true, failure_count: 0,
        last_triggered: None, created_at: senti_chronos::Chronos.utc_now(),
    }))
}

pub async fn list_webhooks(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<Json<Vec<WebhookResponse>>, AppError> {
    let rows = sqlx::query!(
        r#"SELECT endpoint_id, url, events, is_active, failure_count,
                  last_triggered, created_at
           FROM webhook_endpoints WHERE user_hash = $1 ORDER BY created_at DESC"#,
        auth.user_hash,
    ).fetch_all(&state.pg).await
     .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| WebhookResponse {
        endpoint_id: r.endpoint_id, url: r.url, events: r.events,
        secret: None, is_active: r.is_active, failure_count: r.failure_count,
        last_triggered: r.last_triggered, created_at: r.created_at,
    }).collect()))
}

/// Real gap closed (task #325): only create+list existed for webhooks —
/// no way to rotate a compromised secret or remove an endpoint without
/// going straight to the database. Rotation returns the new secret once
/// (same "shown only on creation/rotation" convention as `create_webhook`).
pub async fn rotate_webhook_secret(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(endpoint_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let new_secret = generate_webhook_secret();

    let updated = sqlx::query!(
        r#"UPDATE webhook_endpoints SET secret = $1
           WHERE endpoint_id = $2 AND user_hash = $3
           RETURNING endpoint_id"#,
        new_secret, endpoint_id, auth.user_hash,
    ).fetch_optional(&state.pg).await
     .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    if updated.is_none() {
        return Err(AppError::NotFound("Webhook endpoint not found".to_string()));
    }

    Ok(Json(serde_json::json!({"endpoint_id": endpoint_id, "secret": new_secret})))
}

pub async fn delete_webhook(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(endpoint_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let deleted = sqlx::query!(
        r#"DELETE FROM webhook_endpoints WHERE endpoint_id = $1 AND user_hash = $2 RETURNING endpoint_id"#,
        endpoint_id, auth.user_hash,
    ).fetch_optional(&state.pg).await
     .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    if deleted.is_none() {
        return Err(AppError::NotFound("Webhook endpoint not found".to_string()));
    }

    Ok(Json(serde_json::json!({"deleted": true, "endpoint_id": endpoint_id})))
}

pub async fn get_usage_stats(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<Json<UsageStats>, AppError> {
    let row = sqlx::query!(
        r#"SELECT COUNT(*) as "total?",
                  AVG(latency_ms)::double precision as "avg_ms?",
                  COUNT(*) FILTER (WHERE status_code BETWEEN 200 AND 299) as "successes?",
                  COUNT(*) FILTER (WHERE ul.created_at > NOW() - INTERVAL '24h') as "today?"
           FROM api_usage_log ul
           JOIN api_keys k ON k.key_id = ul.key_id
           WHERE k.user_hash = $1 AND ul.created_at > NOW() - INTERVAL '30d'"#,
        auth.user_hash,
    ).fetch_one(&state.pg).await
     .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    let total     = row.total.unwrap_or(0);
    let successes = row.successes.unwrap_or(0);
    let success_rate = if total > 0 { successes as f64 / total as f64 * 100.0 } else { 100.0 };

    let endpoints = sqlx::query!(
        r#"SELECT ul.endpoint, COUNT(*) as "count?", AVG(ul.latency_ms)::double precision as "avg_ms?"
           FROM api_usage_log ul
           JOIN api_keys k ON k.key_id = ul.key_id
           WHERE k.user_hash = $1 AND ul.created_at > NOW() - INTERVAL '7d'
           GROUP BY ul.endpoint ORDER BY "count?" DESC LIMIT 5"#,
        auth.user_hash,
    ).fetch_all(&state.pg).await.unwrap_or_default();

    Ok(Json(UsageStats {
        total_requests:  total,
        success_rate:    (success_rate * 10.0).round() / 10.0,
        avg_latency_ms:  row.avg_ms.unwrap_or(0.0).round(),
        requests_today:  row.today.unwrap_or(0),
        top_endpoints:   endpoints.into_iter().map(|e| EndpointStat {
            endpoint: e.endpoint,
            count:    e.count.unwrap_or(0),
            avg_ms:   e.avg_ms.unwrap_or(0.0).round(),
        }).collect(),
    }))
}
