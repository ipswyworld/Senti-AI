// core/src/mcp_client/health.rs
//
// Track 2 [AI/LLM Infrastructure] #14 (MCP Layer completion), second pass:
// connection health checks, mirroring the pattern
// models/senti_ml/markets/sources/source_registry.py's health_check()
// already established for market data sources (per-source test_connection(),
// recorded outcome, timeout-bounded) - same idea applied to MCP connections.

use serde::Serialize;
use sqlx::PgPool;
use uuid::Uuid;
use crate::error::CoreError;

/// A connection is marked unhealthy after this many *consecutive* failures,
/// not on the first one - a single timeout is noise, three in a row is a
/// real signal. Matches the general "single anomaly is a signal, not a
/// conclusion" principle used elsewhere in this codebase's fraud/AML
/// detection logic.
const UNHEALTHY_THRESHOLD: i32 = 3;

#[derive(Debug, Serialize)]
pub struct HealthCheckResult {
    pub connection_id: Uuid,
    pub is_healthy:    bool,
    pub latency_ms:    Option<i32>,
    pub error_summary: Option<String>,
}

/// Ping a connection's server_url with a lightweight `tools/list` call
/// (the same RPC `discovery::fetch_remote_tools` uses) and record the
/// outcome. Reuses discovery's own network call rather than a separate
/// bespoke ping, since `tools/list` is already the cheapest real signal
/// that a server is alive and speaking the protocol correctly - a raw TCP
/// ping wouldn't confirm the server is actually a working MCP endpoint.
pub async fn check_connection_health(connection_id: Uuid, pg: &PgPool) -> Result<HealthCheckResult, CoreError> {
    let conn_row = sqlx::query(
        r#"SELECT server_url, access_token FROM mcp_connections WHERE connection_id = $1 AND is_active = TRUE"#,
    )
    .bind(connection_id)
    .fetch_optional(pg)
    .await
    .map_err(|e: sqlx::Error| CoreError::Internal(e.to_string()))?
    .ok_or_else(|| CoreError::ValidationError {
        field: "connection_id".to_string(),
        reason: format!("no active MCP connection {}", connection_id),
    })?;

    use sqlx::Row;
    let server_url = conn_row.get::<String, _>("server_url");
    let access_token = conn_row.get::<Option<String>, _>("access_token");

    let start = std::time::Instant::now();
    let outcome = super::discovery::fetch_remote_tools(&server_url, access_token.as_deref()).await;
    let latency_ms = start.elapsed().as_millis() as i32;

    let (is_healthy, error_summary) = match outcome {
        Ok(_) => (true, None),
        Err(e) => (false, Some(e.to_string())),
    };

    record_check(connection_id, is_healthy, Some(latency_ms), error_summary.as_deref(), pg).await?;

    Ok(HealthCheckResult {
        connection_id,
        is_healthy,
        latency_ms: Some(latency_ms),
        error_summary,
    })
}

async fn record_check(
    connection_id: Uuid,
    is_healthy: bool,
    latency_ms: Option<i32>,
    error_summary: Option<&str>,
    pg: &PgPool,
) -> Result<(), CoreError> {
    sqlx::query(
        r#"INSERT INTO mcp_health_checks (connection_id, is_healthy, latency_ms, error_summary)
           VALUES ($1, $2, $3, $4)"#,
    )
    .bind(connection_id)
    .bind(is_healthy)
    .bind(latency_ms)
    .bind(error_summary)
    .execute(pg)
    .await
    .map_err(|e: sqlx::Error| CoreError::Internal(e.to_string()))?;

    // Denormalized status on mcp_connections itself: bump or reset the
    // consecutive-failure counter, and only flip is_healthy to false once
    // the threshold is actually crossed - a single failed check leaves
    // is_healthy at its previous value, matching the "signal, not
    // conclusion" reasoning in this module's own doc comment above.
    sqlx::query(
        r#"UPDATE mcp_connections SET
               last_health_check_at = NOW(),
               consecutive_health_failures = CASE WHEN $2 THEN 0 ELSE consecutive_health_failures + 1 END,
               is_healthy = CASE
                   WHEN $2 THEN TRUE
                   WHEN consecutive_health_failures + 1 >= $3 THEN FALSE
                   ELSE is_healthy
               END
           WHERE connection_id = $1"#,
    )
    .bind(connection_id)
    .bind(is_healthy)
    .bind(UNHEALTHY_THRESHOLD)
    .execute(pg)
    .await
    .map_err(|e: sqlx::Error| CoreError::Internal(e.to_string()))?;

    Ok(())
}

/// Sweep every active connection - intended for a scheduled background
/// job, same shape as `compliance::retention`'s loop. Returns results for
/// every connection checked so a caller can log/alert on newly-unhealthy
/// ones without a second query.
pub async fn check_all_active_connections(pg: &PgPool) -> Result<Vec<HealthCheckResult>, CoreError> {
    let ids = sqlx::query(r#"SELECT connection_id FROM mcp_connections WHERE is_active = TRUE"#)
        .fetch_all(pg)
        .await
        .map_err(|e: sqlx::Error| CoreError::Internal(e.to_string()))?;

    let mut results = Vec::with_capacity(ids.len());
    for row in ids {
        use sqlx::Row;
        let connection_id = row.get::<Uuid, _>("connection_id");
        // Isolate one bad connection's error from aborting the whole sweep -
        // record what we can and move on, rather than propagating `?` and
        // losing visibility into every other connection's health.
        match check_connection_health(connection_id, pg).await {
            Ok(r) => results.push(r),
            Err(e) => results.push(HealthCheckResult {
                connection_id,
                is_healthy: false,
                latency_ms: None,
                error_summary: Some(e.to_string()),
            }),
        }
    }
    Ok(results)
}
