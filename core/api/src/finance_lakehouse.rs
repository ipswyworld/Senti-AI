// core/api/src/finance_lakehouse.rs
//
// Track 2 [Data/Analytics] #2: Finance Data Lakehouse - read side. Query
// handlers over the materialized views
// data/warehouse/clickhouse/finance_lakehouse.sql defines
// (finance_daily_net_position, finance_monthly_by_source,
// finance_monthly_by_account_type), populated by
// adapters::FinanceLakehouseSink. Distinct from data_platform.rs (the
// operational storage/schema/lineage layer) - this is the actual
// analytical product surface a finance dashboard queries.

use axum::extract::{State, Path, Query};
use axum::Json;
use clickhouse::{Client as ClickhouseClient, Row};
use serde::{Deserialize, Serialize};
use crate::{AppState, error::AppError, auth::Claims};

/// AppState has no clickhouse field - confirmed by checking main.rs
/// directly before writing this: ClickhouseAuditSink (adapters/olap_sink.rs)
/// is defined but never actually instantiated anywhere in main() either,
/// a pre-existing gap this module doesn't attempt to fix. Matches that
/// same file's own constructor pattern instead (a fresh client built from
/// CLICKHOUSE_URL) rather than assuming a shared client this codebase
/// doesn't actually wire up yet.
fn clickhouse_client() -> ClickhouseClient {
    let url = std::env::var("CLICKHOUSE_URL").unwrap_or_else(|_| "http://127.0.0.1:8123".to_string());
    ClickhouseClient::default().with_url(url).with_database("senti_olap")
}

#[derive(Debug, Clone, Serialize, Deserialize, Row)]
pub struct DailyNetPosition {
    pub date:          chrono::NaiveDate,
    pub currency:      String,
    pub total_debit:   f64,
    pub total_credit:  f64,
    pub net_position:  f64,
    pub line_count:    u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Row)]
pub struct MonthlyBySource {
    pub period:            String,
    pub source:             String,
    pub currency:           String,
    pub total_debit:        f64,
    pub total_credit:       f64,
    pub transaction_count:  u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Row)]
pub struct MonthlyByAccountType {
    pub period:        String,
    pub account_type:  String,
    pub currency:       String,
    pub total_debit:    f64,
    pub total_credit:   f64,
    pub net:            f64,
}

#[derive(Debug, Deserialize)]
pub struct DateRangeQuery {
    pub from: Option<String>, // YYYY-MM-DD
    pub to:   Option<String>,
}

/// Real bounds: without a range, default to the trailing 90 days rather
/// than an unbounded scan - a finance dashboard's default view is "recent
/// activity," and an unbounded query against a 7-year-retention fact
/// table is exactly the kind of accidental full-table-scan this default
/// exists to prevent.
fn resolve_range(q: &DateRangeQuery) -> (String, String) {
    let to = q.to.clone().unwrap_or_else(|| chrono::Utc::now().date_naive().to_string());
    let from = q.from.clone().unwrap_or_else(|| {
        (chrono::Utc::now().date_naive() - chrono::Duration::days(90)).to_string()
    });
    (from, to)
}

pub async fn daily_net_position(
    claims: Claims,
    Query(q): Query<DateRangeQuery>,
) -> Result<Json<Vec<DailyNetPosition>>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let (from, to) = resolve_range(&q);

    let rows = clickhouse_client()
        .query(
            "SELECT date, currency, sum(total_debit) AS total_debit, sum(total_credit) AS total_credit, \
             sum(net_position) AS net_position, sum(line_count) AS line_count \
             FROM senti_olap.finance_daily_net_position \
             WHERE tenant_id = ? AND date >= toDate(?) AND date <= toDate(?) \
             GROUP BY date, currency ORDER BY date"
        )
        .bind(&tenant_id)
        .bind(&from)
        .bind(&to)
        .fetch_all::<DailyNetPosition>()
        .await
        .map_err(|e| AppError::Internal(format!("ClickHouse query failed: {}", e)))?;

    Ok(Json(rows))
}

pub async fn monthly_by_source(
    claims: Claims,
    Path(period): Path<String>,
) -> Result<Json<Vec<MonthlyBySource>>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());

    let rows = clickhouse_client()
        .query(
            "SELECT period, source, currency, sum(total_debit) AS total_debit, \
             sum(total_credit) AS total_credit, sum(transaction_count) AS transaction_count \
             FROM senti_olap.finance_monthly_by_source \
             WHERE tenant_id = ? AND period = ? \
             GROUP BY period, source, currency ORDER BY total_credit DESC"
        )
        .bind(&tenant_id)
        .bind(&period)
        .fetch_all::<MonthlyBySource>()
        .await
        .map_err(|e| AppError::Internal(format!("ClickHouse query failed: {}", e)))?;

    Ok(Json(rows))
}

pub async fn monthly_by_account_type(
    claims: Claims,
    Path(period): Path<String>,
) -> Result<Json<Vec<MonthlyByAccountType>>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());

    let rows = clickhouse_client()
        .query(
            "SELECT period, account_type, currency, sum(total_debit) AS total_debit, \
             sum(total_credit) AS total_credit, sum(net) AS net \
             FROM senti_olap.finance_monthly_by_account_type \
             WHERE tenant_id = ? AND period = ? \
             GROUP BY period, account_type, currency ORDER BY account_type"
        )
        .bind(&tenant_id)
        .bind(&period)
        .fetch_all::<MonthlyByAccountType>()
        .await
        .map_err(|e| AppError::Internal(format!("ClickHouse query failed: {}", e)))?;

    Ok(Json(rows))
}

/// Manually trigger a sync for the current tenant - the scheduled-job
/// path is the primary one, but an on-demand trigger matters for "I just
/// posted a big batch of transactions, show me the updated dashboard now"
/// rather than waiting for the next scheduled run.
pub async fn trigger_sync(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let since = chrono::Utc::now() - chrono::Duration::hours(24);

    let clickhouse_url = std::env::var("CLICKHOUSE_URL").unwrap_or_else(|_| "http://127.0.0.1:8123".to_string());
    let sink = crate::adapters::FinanceLakehouseSink::new(&clickhouse_url);
    let synced = sink.sync_tenant(&state.pg, &tenant_id, since).await?;

    Ok(Json(serde_json::json!({ "tenant_id": tenant_id, "rows_synced": synced })))
}
