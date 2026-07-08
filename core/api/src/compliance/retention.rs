// core/api/src/compliance/retention.rs
//
// Track 1 Phase 5.20: data retention policy EXECUTION engine.
//
// `data_retention_policies` (schema) and its CRUD handlers
// (compliance::handlers::set_retention_policy/get_retention_policy)
// already existed — confirmed via a repo-wide search that nothing
// anywhere ever executed a policy. Active policies just sat in the table
// having zero effect: no job ever deleted/anonymized/archived a single
// row because of them. This module is the missing execution engine.
//
// Scope/safety rules, in order of precedence:
//   1. An active `legal_holds` row for a tenant+entity_type blocks every
//      action for that scope, full stop, no matter how overdue the data
//      is. Checked before any delete/anonymize/archive statement runs.
//   2. Only entity_types with a known table mapping (ENTITY_TABLE_MAP)
//      are ever acted on. A policy for an unmapped entity_type is logged
//      and skipped — visibility that "this policy exists but nothing
//      executes it yet" matters as much as executing the mapped ones,
//      rather than silently doing nothing forever.
//   3. `anonymize` on a table with no configured anonymizable columns
//      falls back to `delete` (there's nothing meaningful to null out),
//      logged clearly rather than silently no-op'ing.
//
// Two entry points:
//   - `run_retention_sweep(pg, tenant_filter)` — the actual logic. When
//     `tenant_filter` is `Some(tenant_id)`, only that tenant's active
//     policies run (used by the manual HTTP trigger below, scoped to the
//     caller's own tenant — no new staff/admin auth concept needed since
//     it can never reach outside the caller's tenant). `None` sweeps
//     every tenant (used by the in-process background loop spawned from
//     main.rs, since that's not an HTTP request and needs no per-caller
//     scoping).
//   - The axum handler `trigger_retention_sweep` for on-demand/testing use.
//
// Every run is logged to `retention_sweep_log`
// (migrations/20250101000023_retention_execution.sql) for audit —
// "we deleted/anonymized/archived N rows of X for tenant Y at time Z" is
// itself compliance-relevant evidence.

use axum::extract::State;
use axum::Json;
use sqlx::PgPool;
use std::collections::HashMap;
use crate::{AppState, error::AppError, auth::Claims};

pub struct EntityTableConfig {
    pub table:              &'static str,
    pub pk_column:           &'static str,
    /// Column used as the retention age anchor.
    pub age_column:          &'static str,
    /// Columns nulled out for the `anonymize` action. Empty means
    /// anonymize isn't coherent for this table — falls back to delete.
    pub anonymize_columns:   &'static [&'static str],
}

fn entity_table_map() -> HashMap<&'static str, EntityTableConfig> {
    let mut m = HashMap::new();
    // consent_records: retention counted from whichever of
    // revoked_at/granted_at is more recent — "how long since this
    // consent record became final", not from when it was first granted
    // (a consent granted years ago but revoked yesterday is still fresh
    // evidence, not stale data).
    m.insert("consent_records", EntityTableConfig {
        table: "consent_records", pk_column: "consent_id",
        age_column: "COALESCE(revoked_at, granted_at)",
        anonymize_columns: &["ip_address", "user_agent"],
    });
    m.insert("security_events", EntityTableConfig {
        table: "security_events", pk_column: "event_id",
        age_column: "created_at",
        anonymize_columns: &["source_ip", "user_agent", "payload_hash"],
    });
    m.insert("validation_violations", EntityTableConfig {
        table: "validation_violations", pk_column: "violation_id",
        age_column: "created_at",
        anonymize_columns: &["source_ip", "provided_value"],
    });
    m.insert("session_audit_trail", EntityTableConfig {
        table: "session_audit_trail", pk_column: "audit_id",
        age_column: "created_at",
        anonymize_columns: &["ip_address", "user_agent"],
    });
    m.insert("evidence_vault", EntityTableConfig {
        table: "evidence_vault", pk_column: "evidence_id",
        age_column: "created_at",
        anonymize_columns: &[], // documents — archive/delete only, nothing coherent to null
    });
    m.insert("watchlist_entries", EntityTableConfig {
        table: "watchlist_entries", pk_column: "entry_id",
        age_column: "created_at",
        anonymize_columns: &["match_name"],
    });
    m
}

#[derive(Debug, serde::Serialize)]
pub struct PolicyActionResult {
    pub tenant_id:     String,
    pub entity_type:   String,
    pub action:        String,
    pub rows_affected: u64,
}

#[derive(Debug, Default, serde::Serialize)]
pub struct RetentionSweepReport {
    pub policies_evaluated:        i64,
    pub policies_skipped_unmapped: Vec<String>,
    pub policies_skipped_legal_hold: Vec<String>,
    pub actions:                   Vec<PolicyActionResult>,
}

struct ActivePolicy {
    tenant_id:      String,
    entity_type:    String,
    retention_days: i32,
    action:         String,
}

/// Run the retention sweep. `tenant_filter = Some(id)` restricts to one
/// tenant's policies (used by the HTTP trigger, scoped to the caller's own
/// tenant); `None` sweeps every tenant (used by the background loop).
pub async fn run_retention_sweep(
    pg: &PgPool,
    tenant_filter: Option<&str>,
) -> Result<RetentionSweepReport, sqlx::Error> {
    let map = entity_table_map();
    let mut report = RetentionSweepReport::default();

    let policies: Vec<ActivePolicy> = if let Some(tenant_id) = tenant_filter {
        sqlx::query!(
            r#"SELECT tenant_id, entity_type, retention_days, action
               FROM data_retention_policies
               WHERE is_active = TRUE AND tenant_id = $1"#,
            tenant_id
        )
        .fetch_all(pg)
        .await?
        .into_iter()
        .map(|r| ActivePolicy { tenant_id: r.tenant_id, entity_type: r.entity_type, retention_days: r.retention_days, action: r.action })
        .collect()
    } else {
        sqlx::query!(
            r#"SELECT tenant_id, entity_type, retention_days, action
               FROM data_retention_policies
               WHERE is_active = TRUE"#
        )
        .fetch_all(pg)
        .await?
        .into_iter()
        .map(|r| ActivePolicy { tenant_id: r.tenant_id, entity_type: r.entity_type, retention_days: r.retention_days, action: r.action })
        .collect()
    };

    report.policies_evaluated = policies.len() as i64;

    for policy in policies {
        let Some(cfg) = map.get(policy.entity_type.as_str()) else {
            tracing::warn!(
                "Retention sweep: policy for unmapped entity_type '{}' (tenant {}) skipped — no table mapping exists yet in ENTITY_TABLE_MAP",
                policy.entity_type, policy.tenant_id,
            );
            report.policies_skipped_unmapped.push(format!("{}/{}", policy.tenant_id, policy.entity_type));
            continue;
        };

        // Legal hold check takes precedence over everything else.
        let held: bool = sqlx::query_scalar(
            r#"SELECT EXISTS (
                 SELECT 1 FROM legal_holds
                 WHERE tenant_id = $1
                   AND status = 'active'
                   AND (scope->'entity_types' IS NULL OR scope->'entity_types' ? $2)
               )"#,
        )
        .bind(&policy.tenant_id)
        .bind(&policy.entity_type)
        .fetch_one(pg)
        .await?;

        if held {
            tracing::info!(
                "Retention sweep: {}/{} skipped — active legal hold covers this scope",
                policy.tenant_id, policy.entity_type,
            );
            report.policies_skipped_legal_hold.push(format!("{}/{}", policy.tenant_id, policy.entity_type));
            continue;
        }

        let rows_affected = match policy.action.as_str() {
            "delete"    => execute_delete(pg, cfg, &policy.tenant_id, policy.retention_days).await?,
            "anonymize" => execute_anonymize(pg, cfg, &policy.tenant_id, policy.retention_days).await?,
            "archive"   => execute_archive(pg, cfg, &policy.tenant_id, &policy.entity_type, policy.retention_days).await?,
            other => {
                tracing::warn!(
                    "Retention sweep: unknown action '{}' for {}/{} — skipped, no rows touched",
                    other, policy.tenant_id, policy.entity_type,
                );
                0
            }
        };

        sqlx::query!(
            r#"INSERT INTO retention_sweep_log (tenant_id, entity_type, action, rows_affected, swept_at)
               VALUES ($1, $2, $3, $4, NOW())"#,
            policy.tenant_id, policy.entity_type, policy.action, rows_affected as i64,
        )
        .execute(pg)
        .await?;

        report.actions.push(PolicyActionResult {
            tenant_id:     policy.tenant_id,
            entity_type:   policy.entity_type,
            action:        policy.action,
            rows_affected,
        });
    }

    Ok(report)
}

async fn execute_delete(
    pg: &PgPool, cfg: &EntityTableConfig, tenant_id: &str, retention_days: i32,
) -> Result<u64, sqlx::Error> {
    // Table/column names come only from the hardcoded ENTITY_TABLE_MAP
    // above, never from policy-row user input, so building this string
    // dynamically carries no SQL-injection risk despite not using the
    // compile-time-checked query! macro (which can't accept a
    // runtime-interpolated table name at all).
    let sql = format!(
        "DELETE FROM {table} WHERE tenant_id = $1 AND {age} < NOW() - ($2 || ' days')::INTERVAL",
        table = cfg.table, age = cfg.age_column,
    );
    let result = sqlx::query(&sql)
        .bind(tenant_id)
        .bind(retention_days.to_string())
        .execute(pg)
        .await?;
    Ok(result.rows_affected())
}

async fn execute_anonymize(
    pg: &PgPool, cfg: &EntityTableConfig, tenant_id: &str, retention_days: i32,
) -> Result<u64, sqlx::Error> {
    if cfg.anonymize_columns.is_empty() {
        tracing::warn!(
            "Retention sweep: anonymize requested for {} but no anonymizable columns are configured — falling back to delete",
            cfg.table,
        );
        return execute_delete(pg, cfg, tenant_id, retention_days).await;
    }

    let set_clause = cfg.anonymize_columns.iter()
        .map(|c| format!("{} = NULL", c))
        .collect::<Vec<_>>()
        .join(", ");

    let sql = format!(
        "UPDATE {table} SET {set_clause} WHERE tenant_id = $1 AND {age} < NOW() - ($2 || ' days')::INTERVAL",
        table = cfg.table, set_clause = set_clause, age = cfg.age_column,
    );
    let result = sqlx::query(&sql)
        .bind(tenant_id)
        .bind(retention_days.to_string())
        .execute(pg)
        .await?;
    Ok(result.rows_affected())
}

async fn execute_archive(
    pg: &PgPool, cfg: &EntityTableConfig, tenant_id: &str, entity_type: &str, retention_days: i32,
) -> Result<u64, sqlx::Error> {
    // Snapshot the full row as JSON into retention_archive_log before
    // deleting — "archive" means the data is preserved in an
    // audit-appropriate form, not that it silently vanishes like a plain
    // delete would.
    let snapshot_sql = format!(
        r#"INSERT INTO retention_archive_log (tenant_id, entity_type, entity_id, snapshot)
           SELECT tenant_id, $3, {pk}::TEXT, row_to_json(t)
           FROM {table} t
           WHERE tenant_id = $1 AND {age} < NOW() - ($2 || ' days')::INTERVAL"#,
        pk = cfg.pk_column, table = cfg.table, age = cfg.age_column,
    );
    sqlx::query(&snapshot_sql)
        .bind(tenant_id)
        .bind(retention_days.to_string())
        .bind(entity_type)
        .execute(pg)
        .await?;

    execute_delete(pg, cfg, tenant_id, retention_days).await
}

/// Manual/on-demand trigger, scoped to the caller's own tenant only — no
/// new staff/admin auth concept needed since it can never reach outside
/// `claims.tenant_id`. The full cross-tenant sweep only ever runs via
/// `run_retention_scheduler_loop`'s in-process background loop below.
pub async fn trigger_retention_sweep(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<Json<RetentionSweepReport>, AppError> {
    let tenant_id = claims.tenant_id.clone()
        .ok_or_else(|| AppError::Validation("Retention sweep requires a tenant context".to_string()))?;

    let report = run_retention_sweep(&state.pg, Some(&tenant_id))
        .await
        .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(report))
}

/// Spawned once from main.rs at startup. Runs a full (all-tenant) sweep
/// once a day. Deliberately self-contained (no dependency on the
/// scheduler.py -> core/api `/internal/*` HTTP pattern, which — confirmed
/// during this work — doesn't actually exist anywhere yet despite
/// scheduler.py already calling several such endpoints; that's a
/// separate, pre-existing gap, not something papered over here).
pub async fn run_retention_scheduler_loop(pg: PgPool) {
    let mut interval = tokio::time::interval(std::time::Duration::from_secs(24 * 60 * 60));
    loop {
        interval.tick().await;
        tracing::info!("Retention sweep: starting scheduled all-tenant run");
        match run_retention_sweep(&pg, None).await {
            Ok(report) => {
                tracing::info!(
                    "Retention sweep complete: {} policies evaluated, {} actions taken, {} skipped (unmapped), {} skipped (legal hold)",
                    report.policies_evaluated, report.actions.len(),
                    report.policies_skipped_unmapped.len(), report.policies_skipped_legal_hold.len(),
                );
            }
            Err(e) => tracing::error!("Retention sweep failed: {}", e),
        }
    }
}
