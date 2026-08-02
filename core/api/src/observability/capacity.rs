// core/api/src/observability/capacity.rs
//
// Operations audit gap closed (task #334): docs/runbooks/disaster_recovery.md
// itself flags capacity planning as "unmeasured" — "re-time this section
// after the next drill run and record the actual number" was the closest
// thing to a capacity plan this repo had, and nothing computed real
// numbers. This queries Postgres's own real system catalogs
// (pg_database_size, pg_stat_activity, pg_total_relation_size) rather
// than fabricating capacity estimates, and persists each snapshot so
// growth-over-time is a real computed delta against actual history, not
// a guess.

use axum::extract::State;
use axum::Json;
use serde::Serialize;
use crate::{AppState, error::AppError, auth::Claims};

#[derive(Debug, Serialize)]
pub struct TableSize {
    pub table_name: String,
    pub size_bytes: i64,
}

#[derive(Debug, Serialize)]
pub struct CapacitySnapshot {
    pub db_size_bytes:      i64,
    pub active_connections: i32,
    pub max_connections:    i32,
    pub connection_pct:     f64,
    pub largest_tables:     Vec<TableSize>,
    pub captured_at:        chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Serialize)]
pub struct CapacityReport {
    pub current:              CapacitySnapshot,
    /// Growth vs. the oldest snapshot within the last 30 days, if one
    /// exists — real delta, not an estimate. `None` when this is the
    /// first snapshot or no prior one falls in that window yet.
    pub db_growth_bytes_30d:  Option<i64>,
    pub previous_snapshot_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// GET /api/v2/ops/capacity — real, live Postgres capacity snapshot.
/// Staff-only (spans the whole platform, not one tenant). Every call
/// also persists a snapshot row, building the real history this endpoint
/// itself reads to compute growth on the NEXT call.
pub async fn capacity_report(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<Json<CapacityReport>, AppError> {
    if claims.tier != "staff" {
        return Err(AppError::Auth("Capacity planning data requires staff authentication".to_string()));
    }

    let db_size: i64 = sqlx::query_scalar!(
        r#"SELECT pg_database_size(current_database()) as "size!""#
    )
    .fetch_one(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    let active_connections: i64 = sqlx::query_scalar!(
        r#"SELECT COUNT(*) as "count!" FROM pg_stat_activity WHERE datname = current_database()"#
    )
    .fetch_one(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    let max_connections: String = sqlx::query_scalar!(
        r#"SELECT current_setting('max_connections') as "setting!""#
    )
    .fetch_one(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    let max_connections: i32 = max_connections.parse().unwrap_or(100);

    let table_rows = sqlx::query!(
        r#"SELECT relname as "table_name!", pg_total_relation_size(c.oid)::bigint as "size_bytes!"
           FROM pg_class c
           JOIN pg_namespace n ON n.oid = c.relnamespace
           WHERE c.relkind = 'r' AND n.nspname = 'public'
           ORDER BY 2 DESC LIMIT 10"#
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    let largest_tables: Vec<TableSize> = table_rows.into_iter()
        .map(|r| TableSize { table_name: r.table_name, size_bytes: r.size_bytes })
        .collect();

    let largest_tables_json = serde_json::to_value(&largest_tables)
        .map_err(|e| AppError::Internal(format!("Failed to serialize table sizes: {}", e)))?;

    let now = senti_chronos::Chronos.utc_now();

    // Real prior snapshot lookup, before inserting the current one, so
    // the growth delta is against real history, not the row we're about
    // to write.
    let prior = sqlx::query!(
        r#"SELECT db_size_bytes, captured_at FROM capacity_snapshots
           WHERE captured_at > NOW() - INTERVAL '30 days'
           ORDER BY captured_at ASC LIMIT 1"#
    )
    .fetch_optional(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    sqlx::query!(
        r#"INSERT INTO capacity_snapshots (db_size_bytes, active_connections, max_connections, largest_tables, captured_at)
           VALUES ($1, $2, $3, $4, $5)"#,
        db_size, active_connections as i32, max_connections, largest_tables_json, now,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    let (db_growth_bytes_30d, previous_snapshot_at) = match prior {
        Some(p) => (Some(db_size - p.db_size_bytes), Some(p.captured_at)),
        None => (None, None),
    };

    Ok(Json(CapacityReport {
        current: CapacitySnapshot {
            db_size_bytes: db_size,
            active_connections: active_connections as i32,
            max_connections,
            connection_pct: (active_connections as f64 / max_connections.max(1) as f64 * 1000.0).round() / 10.0,
            largest_tables,
            captured_at: now,
        },
        db_growth_bytes_30d,
        previous_snapshot_at,
    }))
}

#[derive(Debug, Serialize)]
pub struct CellStatus {
    pub cell_id:               String,
    pub region:                String,
    pub status:                String,
    pub capacity_max_tenants:  Option<i32>,
    pub shard_ids:              Vec<i32>,
    pub last_health_check_at:  Option<chrono::DateTime<chrono::Utc>>,
}

/// GET /api/v2/ops/cells — real cell inventory + the health status
/// db::cell_registry::run_cell_health_loop (task #356) actually checks
/// every 2 minutes, not a static list. Staff-only, same reasoning as
/// capacity_report above - this spans the whole platform.
pub async fn list_cells(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<Json<Vec<CellStatus>>, AppError> {
    if claims.tier != "staff" {
        return Err(AppError::Auth("Cell topology data requires staff authentication".to_string()));
    }

    let cells = sqlx::query!(
        r#"SELECT cell_id, region, status, capacity_max_tenants, last_health_check_at FROM cells ORDER BY cell_id"#
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    let mut result = Vec::with_capacity(cells.len());
    for c in cells {
        let shard_ids: Vec<i32> = sqlx::query_scalar!(
            "SELECT shard_id FROM shard_cell_map WHERE cell_id = $1", c.cell_id,
        )
        .fetch_all(&state.pg)
        .await
        .unwrap_or_default();

        result.push(CellStatus {
            cell_id: c.cell_id,
            region: c.region,
            status: c.status,
            capacity_max_tenants: c.capacity_max_tenants,
            shard_ids,
            last_health_check_at: c.last_health_check_at,
        });
    }

    Ok(Json(result))
}
