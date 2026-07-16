// core/src/mcp_client/quotas.rs
//
// Track 2 [AI/LLM Infrastructure] #14 (MCP Layer completion), second pass:
// per-connection call-rate limits. Computed from mcp_tool_call_log at read
// time rather than trusting a running counter, so a crash mid-request can't
// leave the counter permanently wrong - the same reasoning
// payment_link_reversals used for an auditable trail over a mutable total.

use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;
use crate::error::CoreError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuotaLimits {
    pub connection_id:        Uuid,
    pub max_calls_per_minute: i32,
    pub max_calls_per_day:    i32,
}

#[derive(Debug, Serialize)]
pub struct QuotaStatus {
    pub connection_id:        Uuid,
    pub calls_last_minute:    i64,
    pub calls_last_day:       i64,
    pub max_calls_per_minute: i32,
    pub max_calls_per_day:    i32,
    pub is_within_limits:     bool,
}

/// Set (or reset) the quota for a connection. A missing row means the
/// defaults declared on `mcp_connection_quotas` apply - this only needs
/// calling when a caller wants a non-default limit, matching the same
/// "absence = default" pattern `mcp_tool_permissions` already uses.
pub async fn set_quota(limits: QuotaLimits, pg: &PgPool) -> Result<(), CoreError> {
    if limits.max_calls_per_minute <= 0 || limits.max_calls_per_day <= 0 {
        return Err(CoreError::ValidationError {
            field: "max_calls_per_minute/max_calls_per_day".to_string(),
            reason: "quota limits must be positive".to_string(),
        });
    }
    sqlx::query(
        r#"INSERT INTO mcp_connection_quotas (connection_id, max_calls_per_minute, max_calls_per_day, updated_at)
           VALUES ($1, $2, $3, NOW())
           ON CONFLICT (connection_id) DO UPDATE SET
               max_calls_per_minute = EXCLUDED.max_calls_per_minute,
               max_calls_per_day    = EXCLUDED.max_calls_per_day,
               updated_at           = NOW()"#,
    )
    .bind(limits.connection_id)
    .bind(limits.max_calls_per_minute)
    .bind(limits.max_calls_per_day)
    .execute(pg)
    .await
    .map_err(|e: sqlx::Error| CoreError::Internal(e.to_string()))?;
    Ok(())
}

/// Check whether a connection currently has quota headroom for another
/// call - call this before `discovery::fetch_remote_tools`/an actual tool
/// invocation, not after, so a call that would breach the limit is never
/// attempted in the first place.
pub async fn check_quota(connection_id: Uuid, pg: &PgPool) -> Result<QuotaStatus, CoreError> {
    let limits_row = sqlx::query(
        r#"SELECT max_calls_per_minute, max_calls_per_day
           FROM mcp_connection_quotas WHERE connection_id = $1"#,
    )
    .bind(connection_id)
    .fetch_optional(pg)
    .await
    .map_err(|e: sqlx::Error| CoreError::Internal(e.to_string()))?;

    // Defaults mirror the column defaults on mcp_connection_quotas itself,
    // so an unconfigured connection is still meaningfully rate-limited.
    let (max_per_minute, max_per_day) = if let Some(r) = limits_row {
        use sqlx::Row;
        (r.get::<i32, _>("max_calls_per_minute"), r.get::<i32, _>("max_calls_per_day"))
    } else {
        (60, 10000)
    };

    let counts_row = sqlx::query(
        r#"SELECT
               COUNT(*) FILTER (WHERE called_at > NOW() - INTERVAL '1 minute') AS last_minute,
               COUNT(*) FILTER (WHERE called_at > NOW() - INTERVAL '1 day')    AS last_day
           FROM mcp_tool_call_log WHERE connection_id = $1"#,
    )
    .bind(connection_id)
    .fetch_one(pg)
    .await
    .map_err(|e: sqlx::Error| CoreError::Internal(e.to_string()))?;

    use sqlx::Row;
    let calls_last_minute = counts_row.get::<i64, _>("last_minute");
    let calls_last_day = counts_row.get::<i64, _>("last_day");

    let is_within_limits =
        calls_last_minute < max_per_minute as i64 && calls_last_day < max_per_day as i64;

    Ok(QuotaStatus {
        connection_id,
        calls_last_minute,
        calls_last_day,
        max_calls_per_minute: max_per_minute,
        max_calls_per_day: max_per_day,
        is_within_limits,
    })
}

/// Record a call attempt - call this immediately before dispatching (so
/// `check_quota` on the very next call sees it), then `record_call_outcome`
/// once it resolves. Splitting record-then-update (rather than one
/// insert-after-the-fact) means an in-flight call still counts toward the
/// minute/day windows if it's slow, which is the behavior a rate limit is
/// actually meant to enforce.
pub async fn record_call_start(connection_id: Uuid, tool_name: &str, pg: &PgPool) -> Result<Uuid, CoreError> {
    let call_id = Uuid::new_v4();
    sqlx::query(
        r#"INSERT INTO mcp_tool_call_log (call_id, connection_id, tool_name) VALUES ($1, $2, $3)"#,
    )
    .bind(call_id)
    .bind(connection_id)
    .bind(tool_name)
    .execute(pg)
    .await
    .map_err(|e: sqlx::Error| CoreError::Internal(e.to_string()))?;
    Ok(call_id)
}

pub async fn record_call_outcome(
    call_id: Uuid,
    succeeded: bool,
    latency_ms: i32,
    error_summary: Option<&str>,
    pg: &PgPool,
) -> Result<(), CoreError> {
    sqlx::query(
        r#"UPDATE mcp_tool_call_log SET succeeded = $1, latency_ms = $2, error_summary = $3 WHERE call_id = $4"#,
    )
    .bind(succeeded)
    .bind(latency_ms)
    .bind(error_summary)
    .bind(call_id)
    .execute(pg)
    .await
    .map_err(|e: sqlx::Error| CoreError::Internal(e.to_string()))?;
    Ok(())
}
