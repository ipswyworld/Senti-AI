// core/api/src/semantic_layer.rs
//
// A real gap closed: audited the codebase for a "semantic layer" (a single place that
// defines business metrics consistently, so dashboards/AI agents/reports don't each
// reimplement the same aggregation differently) - fee/ computes individual FORMULAS
// (PAYE, EMI, VAT), knowledge_graph.rs models entity/relationship ONTOLOGY, neither is
// this. This module is the real, minimal version: a discoverable catalog
// (metric_definitions, migrations/20250101000072_metric_definitions.sql) plus compiled
// resolver functions dispatched by `computation_ref`.
//
// Deliberately NOT a dynamic-SQL execution engine - each resolver below is a normal,
// parameterized query against tables ledger_widgets.rs already posts to (Task #240), so
// there's no risk of an admin-authored SQL string being exec'd at request time. Adding a
// new metric means adding a match arm here plus a catalog row, not a new bespoke endpoint
// scattered across dashboards/reports/agents independently computing their own version.

use axum::{
    extract::{Path, Query, State},
    Json,
};
use serde::{Deserialize, Serialize};
use sqlx::Row;
use chrono::NaiveDate;
use crate::{AppState, error::AppError};
use crate::auth::extractor::AuthUser;
use crate::api::handlers::workspace_config::require_tenant;

#[derive(Debug, Serialize)]
pub struct MetricDefinitionSummary {
    pub metric_key:      String,
    pub display_name:    String,
    pub description:     String,
    pub domain:          String,
    pub unit:            String,
    pub required_params: serde_json::Value,
    pub owner_team:       String,
}

/// GET /api/v2/metrics - the catalog. This is the actual point of a semantic layer:
/// one queryable list of what metrics exist and what they mean, instead of each consumer
/// discovering (or guessing) what's available by reading application code.
pub async fn list_metrics(State(state): State<AppState>) -> Result<Json<Vec<MetricDefinitionSummary>>, AppError> {
    let rows = sqlx::query(
        "SELECT metric_key, display_name, description, domain, unit, required_params, owner_team \
         FROM metric_definitions ORDER BY domain, metric_key"
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let metrics = rows.into_iter().map(|row| MetricDefinitionSummary {
        metric_key:      row.try_get("metric_key").unwrap_or_default(),
        display_name:    row.try_get("display_name").unwrap_or_default(),
        description:     row.try_get("description").unwrap_or_default(),
        domain:          row.try_get("domain").unwrap_or_default(),
        unit:            row.try_get("unit").unwrap_or_default(),
        required_params: row.try_get("required_params").unwrap_or(serde_json::Value::Null),
        owner_team:      row.try_get("owner_team").unwrap_or_default(),
    }).collect();

    Ok(Json(metrics))
}

#[derive(Debug, Serialize)]
pub struct MetricValue {
    pub metric_key: String,
    pub value:      f64,
    pub unit:       String,
    pub params:     serde_json::Value,
}

#[derive(Debug, Deserialize)]
pub struct ResolveQuery {
    pub start_date: Option<NaiveDate>,
    pub end_date:   Option<NaiveDate>,
}

/// GET /api/v2/metrics/:key/resolve?start_date=...&end_date=... - computes the metric's real current value for the
/// caller's tenant. Dispatches on `computation_ref` (fetched from the catalog, so a typo'd
/// key returns a clear NotFound rather than silently matching nothing) to a compiled
/// resolver - see the match arms below.
pub async fn resolve_metric(
    State(state): State<AppState>,
    auth:         AuthUser,
    Path(key):    Path<String>,
    Query(q):     Query<ResolveQuery>,
) -> Result<Json<MetricValue>, AppError> {
    let tenant_id = require_tenant(&auth)?;

    let computation_ref: String = sqlx::query_scalar(
        "SELECT computation_ref FROM metric_definitions WHERE metric_key = $1"
    )
    .bind(&key)
    .fetch_optional(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::NotFound(format!("No metric registered under key '{key}'")))?;

    let (value, unit) = match computation_ref.as_str() {
        "ledger.sales_revenue_total" => {
            let (start, end) = require_date_range(&q)?;
            let v: f64 = sqlx::query_scalar(
                "SELECT COALESCE(SUM(l.credit), 0)::float8 \
                 FROM gl_journal_lines l \
                 JOIN gl_journal_entries j ON j.journal_id = l.journal_id \
                 JOIN gl_accounts a ON a.account_id = l.account_id \
                 WHERE j.tenant_id = $1 AND j.source = 'pos' AND a.code = '4010' \
                   AND j.date BETWEEN $2 AND $3"
            )
            .bind(tenant_id).bind(start).bind(end)
            .fetch_one(&state.pg).await
            .map_err(|e| AppError::Internal(e.to_string()))?;
            (v, "KES")
        }
        "ledger.expense_total" => {
            let (start, end) = require_date_range(&q)?;
            let v: f64 = sqlx::query_scalar(
                "SELECT COALESCE(SUM(l.debit), 0)::float8 \
                 FROM gl_journal_lines l \
                 JOIN gl_journal_entries j ON j.journal_id = l.journal_id \
                 WHERE j.tenant_id = $1 AND j.source = 'expense' \
                   AND j.date BETWEEN $2 AND $3"
            )
            .bind(tenant_id).bind(start).bind(end)
            .fetch_one(&state.pg).await
            .map_err(|e| AppError::Internal(e.to_string()))?;
            (v, "KES")
        }
        "ledger.debt_outstanding_total" => {
            // A-26: from the ledger's Accounts Receivable account (1040), not the entities' JSONB balance_owed
            // copy. The AR account holds every credit sale and debt payment ever posted, including those from
            // before journal lines named their customer (migration 127).
            let v: f64 = sqlx::query_scalar(
                "SELECT COALESCE(SUM(l.debit - l.credit), 0)::float8 \
                 FROM gl_journal_lines l \
                 JOIN gl_journal_entries j ON j.journal_id = l.journal_id \
                 JOIN gl_accounts a ON a.account_id = l.account_id \
                 WHERE j.tenant_id = $1 AND a.tenant_id = $1 AND a.code = '1040'"
            )
            .bind(tenant_id)
            .fetch_one(&state.pg).await
            .map_err(|e| AppError::Internal(e.to_string()))?;
            (v, "KES")
        }
        other => return Err(AppError::Internal(format!(
            "Metric '{key}' is registered with computation_ref '{other}' but no resolver exists for it - \
             this is a catalog/code drift bug, not a caller error."
        ))),
    };

    Ok(Json(MetricValue {
        metric_key: key,
        value,
        unit: unit.to_string(),
        params: serde_json::json!({ "start_date": q.start_date, "end_date": q.end_date }),
    }))
}

fn require_date_range(q: &ResolveQuery) -> Result<(NaiveDate, NaiveDate), AppError> {
    match (q.start_date, q.end_date) {
        (Some(s), Some(e)) => Ok((s, e)),
        _ => Err(AppError::Validation(
            "This metric requires ?start_date=YYYY-MM-DD&end_date=YYYY-MM-DD".to_string()
        )),
    }
}
