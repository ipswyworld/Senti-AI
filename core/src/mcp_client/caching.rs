// core/src/mcp_client/caching.rs
//
// Track 2 [AI/LLM Infrastructure] #14 (MCP Layer completion), second pass:
// tool-call result caching. TTL is per-call-site, not global, since a
// static reference-data tool and a live balance-lookup tool have very
// different staleness tolerances - the caller decides the TTL, this module
// just stores/serves/expires it.

use serde_json::Value;
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;
use crate::error::CoreError;

/// Deterministic cache key from connection + tool + a hash of the request
/// args - hashing rather than storing raw args in the key keeps the key
/// bounded and avoids putting potentially sensitive call arguments
/// (account numbers, identifiers) directly into a plaintext primary key.
fn cache_key(connection_id: Uuid, tool_name: &str, args: &Value) -> (String, String) {
    let args_str = args.to_string();
    let mut hasher = Sha256::new();
    hasher.update(args_str.as_bytes());
    let args_hash = format!("{:x}", hasher.finalize());
    (format!("{}:{}:{}", connection_id, tool_name, args_hash), args_hash)
}

/// Look up a cached result, honoring expiry (an expired row simply isn't
/// returned, it's cleaned up lazily by `purge_expired` rather than deleted
/// synchronously on every miss - deleting on read would turn every cache
/// miss into a write, which defeats part of the point of caching).
pub async fn get_cached(
    connection_id: Uuid,
    tool_name: &str,
    args: &Value,
    pg: &PgPool,
) -> Result<Option<Value>, CoreError> {
    let (key, _) = cache_key(connection_id, tool_name, args);
    let row = sqlx::query(
        r#"SELECT result FROM mcp_tool_cache WHERE cache_key = $1 AND expires_at > NOW()"#,
    )
    .bind(key)
    .fetch_optional(pg)
    .await
    .map_err(|e: sqlx::Error| CoreError::Internal(e.to_string()))?;
    if let Some(r) = row {
        use sqlx::Row;
        Ok(r.get::<Option<Value>, _>("result"))
    } else {
        Ok(None)
    }
}

/// Store a result with a caller-specified TTL. `ttl_secs` of 0 or less is
/// rejected rather than silently caching forever or not at all - an
/// explicit TTL is a deliberate design choice per call site, not something
/// to default away.
pub async fn put_cached(
    connection_id: Uuid,
    tool_name: &str,
    args: &Value,
    result: &Value,
    ttl_secs: i64,
    pg: &PgPool,
) -> Result<(), CoreError> {
    if ttl_secs <= 0 {
        return Err(CoreError::ValidationError {
            field: "ttl_secs".to_string(),
            reason: "cache TTL must be a positive number of seconds".to_string(),
        });
    }
    let (key, args_hash) = cache_key(connection_id, tool_name, args);
    sqlx::query(
        r#"INSERT INTO mcp_tool_cache (cache_key, connection_id, tool_name, args_hash, result, cached_at, expires_at)
           VALUES ($1, $2, $3, $4, $5, NOW(), NOW() + ($6 || ' seconds')::interval)
           ON CONFLICT (cache_key) DO UPDATE SET
               result     = EXCLUDED.result,
               cached_at  = NOW(),
               expires_at = NOW() + ($6 || ' seconds')::interval"#,
    )
    .bind(key)
    .bind(connection_id)
    .bind(tool_name)
    .bind(args_hash)
    .bind(result)
    .bind(ttl_secs.to_string())
    .execute(pg)
    .await
    .map_err(|e: sqlx::Error| CoreError::Internal(e.to_string()))?;
    Ok(())
}

/// Invalidate every cached result for a connection - call this whenever a
/// connection's discovered tool schema changes (a stale cached result for
/// a tool whose contract just changed is worse than no cache at all).
pub async fn invalidate_connection(connection_id: Uuid, pg: &PgPool) -> Result<u64, CoreError> {
    let result = sqlx::query(
        r#"DELETE FROM mcp_tool_cache WHERE connection_id = $1"#,
    )
    .bind(connection_id)
    .execute(pg)
    .await
    .map_err(|e: sqlx::Error| CoreError::Internal(e.to_string()))?;
    Ok(result.rows_affected())
}

/// Housekeeping sweep for rows past expiry - intended to run on a
/// schedule (same shape as `compliance::retention`'s background loop),
/// not on every read.
pub async fn purge_expired(pg: &PgPool) -> Result<u64, CoreError> {
    let result = sqlx::query(r#"DELETE FROM mcp_tool_cache WHERE expires_at <= NOW()"#)
        .execute(pg)
        .await
        .map_err(|e: sqlx::Error| CoreError::Internal(e.to_string()))?;
    Ok(result.rows_affected())
}
