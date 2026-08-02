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
use axum::response::{IntoResponse, Response};
use axum::http::{StatusCode, header};
use axum::Json;
use clickhouse::{Client as ClickhouseClient, Row};
use serde::{Deserialize, Serialize};
use crate::{AppState, error::AppError, auth::Claims};

/// AppState has no clickhouse field - confirmed by checking main.rs
/// directly before writing this: ClickhouseAuditSink (adapters/olap_sink.rs)
/// is defined but never actually instantiated anywhere in main() either,
/// a pre-existing gap this module doesn't attempt to fix.
///
/// Real gap closed (task #329): the previous version of this function
/// built a brand-new `ClickhouseClient` (and, underneath it, a brand-new
/// `reqwest::Client` with its own fresh connection pool) on every single
/// request — every finance dashboard load paid a full TCP/TLS handshake
/// to ClickHouse instead of reusing a warm connection. `OnceLock` gives
/// one process-wide client, built once, matching the same "construct
/// once, reuse the connection pool" discipline this codebase already
/// applies to its Postgres/Redis pools in `main.rs`.
static CLICKHOUSE_CLIENT: std::sync::OnceLock<ClickhouseClient> = std::sync::OnceLock::new();

fn clickhouse_client() -> ClickhouseClient {
    CLICKHOUSE_CLIENT.get_or_init(|| {
        let url = std::env::var("CLICKHOUSE_URL").unwrap_or_else(|_| "http://127.0.0.1:8123".to_string());
        ClickhouseClient::default().with_url(url).with_database("senti_olap")
    }).clone()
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

// ── CSV EXPORT (real gap #329) ────────────────────────────────────
//
// docgen.rs's report generation is fixed-template PDF/PPTX/ZIP only — no
// CSV export existed anywhere for these three analytical endpoints,
// confirmed by grep before writing this. A finance/BI user pulling data
// into their own spreadsheet needs a plain CSV, not a PDF. Hand-rolled
// (no new `csv` crate dependency) since each row shape is small and
// fixed — matches this codebase's general preference for hand-rolled
// serialization over pulling in a crate for a few lines of formatting.

fn csv_response(filename: &str, body: String) -> Response {
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8".to_string()),
            (header::CONTENT_DISPOSITION, format!("attachment; filename=\"{}\"", filename)),
        ],
        body,
    ).into_response()
}

/// csv-escapes a field: wraps in quotes and doubles any embedded quote if
/// the field contains a comma, quote, or newline — the real minimum RFC
/// 4180 requires, not a naive comma-join that breaks on the first comma
/// inside a value.
fn csv_field(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

pub async fn daily_net_position_csv(
    claims: Claims,
    Query(q): Query<DateRangeQuery>,
) -> Result<Response, AppError> {
    let Json(rows) = daily_net_position(claims, Query(q)).await?;
    let mut out = String::from("date,currency,total_debit,total_credit,net_position,line_count\n");
    for r in &rows {
        out.push_str(&format!("{},{},{},{},{},{}\n", r.date, csv_field(&r.currency), r.total_debit, r.total_credit, r.net_position, r.line_count));
    }
    Ok(csv_response("daily_net_position.csv", out))
}

pub async fn monthly_by_source_csv(
    claims: Claims,
    Path(period): Path<String>,
) -> Result<Response, AppError> {
    let Json(rows) = monthly_by_source(claims, Path(period)).await?;
    let mut out = String::from("period,source,currency,total_debit,total_credit,transaction_count\n");
    for r in &rows {
        out.push_str(&format!("{},{},{},{},{},{}\n", csv_field(&r.period), csv_field(&r.source), csv_field(&r.currency), r.total_debit, r.total_credit, r.transaction_count));
    }
    Ok(csv_response("monthly_by_source.csv", out))
}

pub async fn monthly_by_account_type_csv(
    claims: Claims,
    Path(period): Path<String>,
) -> Result<Response, AppError> {
    let Json(rows) = monthly_by_account_type(claims, Path(period)).await?;
    let mut out = String::from("period,account_type,currency,total_debit,total_credit,net\n");
    for r in &rows {
        out.push_str(&format!("{},{},{},{},{},{}\n", csv_field(&r.period), csv_field(&r.account_type), csv_field(&r.currency), r.total_debit, r.total_credit, r.net));
    }
    Ok(csv_response("monthly_by_account_type.csv", out))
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
