// core/api/src/chronos_time_travel.rs
//
// Track 2 [DevOps/Security] #4: Chronos Time-Travel / Replay / Temporal
// Queries - "flagged X in the original audit, confirmed still absent.
// Powers 'what did my business look like 18 months ago'/'undo everything
// after March 6.'" platform/chronos/src/simulation.rs's SimulationClock
// is a mockable clock for tests (advance/rewind/freeze a clock value) -
// genuinely useful for deterministic test runs, but not the same thing as
// this: reconstructing actual historical BUSINESS STATE from real data,
// which is what "what did my business look like 18 months ago" needs.
//
// Source of truth: gl_journal_entries/gl_journal_lines
// (migrations/20250100000012_extended_sentibusiness.sql) is already a
// real append-only double-entry ledger - every posted entry has a
// created_at and a date, and entries are never mutated in place (a
// correction is a new reversing entry via reversed_by/reversal_of, not an
// UPDATE). That append-only property is exactly what makes point-in-time
// reconstruction possible without a separate event-sourcing system: sum
// every posted line up to a target date/time and you have the real
// account balance as of that moment, not an approximation.

use axum::extract::{State, Path, Query};
use axum::Json;
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::{AppState, error::AppError, auth::Claims};

#[derive(Debug, Serialize)]
pub struct PointInTimeBalance {
    pub account_id:    Uuid,
    pub account_name:  String,
    pub account_type:  String,
    pub as_of_date:    NaiveDate,
    pub balance:       f64,     // credit - debit, matching gl_account_balances' own sign convention
    pub entry_count:   i64,     // how many posted lines contributed - lets a caller sanity-check
                                 // "zero entries" (account didn't exist yet) vs a genuine zero balance
}

#[derive(Debug, Deserialize)]
pub struct AsOfQuery {
    pub as_of: String, // YYYY-MM-DD
}

/// "What did my business look like on <date>" for one account -
/// reconstructed by summing every posted journal line dated on or before
/// as_of, not read from a pre-computed snapshot (gl_account_balances is a
/// period-cached convenience table for the CURRENT period; this
/// deliberately recomputes from the raw ledger so it's correct for any
/// arbitrary historical date, not just whatever periods happen to have a
/// cached balance row).
pub async fn account_balance_as_of(
    State(state): State<AppState>,
    claims: Claims,
    Path(account_id): Path<Uuid>,
    Query(q): Query<AsOfQuery>,
) -> Result<Json<PointInTimeBalance>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let as_of = NaiveDate::parse_from_str(&q.as_of, "%Y-%m-%d")
        .map_err(|_| AppError::ValidationError {
            field: "as_of".to_string(),
            reason: "must be YYYY-MM-DD".to_string(),
        })?;

    let account = sqlx::query!(
        r#"SELECT account_name, account_type FROM gl_accounts WHERE account_id = $1"#,
        account_id,
    )
    .fetch_optional(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::NotFound(format!("account {} not found", account_id)))?;

    let agg = sqlx::query!(
        r#"SELECT
               COALESCE(SUM(l.credit), 0) - COALESCE(SUM(l.debit), 0) AS "balance!",
               COUNT(*)                                                AS "entry_count!"
           FROM gl_journal_lines l
           JOIN gl_journal_entries e ON e.journal_id = l.journal_id
           WHERE e.tenant_id = $1 AND l.account_id = $2
             AND e.date <= $3 AND e.status = 'posted'"#,
        tenant_id, account_id, as_of,
    )
    .fetch_one(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(PointInTimeBalance {
        account_id, account_name: account.account_name, account_type: account.account_type,
        as_of_date: as_of,
        balance: agg.balance.to_string().parse().unwrap_or(0.0),
        entry_count: agg.entry_count,
    }))
}

/// Every account's balance as of a date, in one call - the actual "what
/// did my business look like on this date" view (a full point-in-time
/// balance sheet), not just one account at a time.
pub async fn business_snapshot_as_of(
    State(state): State<AppState>,
    claims: Claims,
    Query(q): Query<AsOfQuery>,
) -> Result<Json<Vec<PointInTimeBalance>>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let as_of = NaiveDate::parse_from_str(&q.as_of, "%Y-%m-%d")
        .map_err(|_| AppError::ValidationError { field: "as_of".to_string(), reason: "must be YYYY-MM-DD".to_string() })?;

    let rows = sqlx::query!(
        r#"SELECT
               a.account_id, a.account_name, a.account_type,
               COALESCE(SUM(l.credit), 0) - COALESCE(SUM(l.debit), 0) AS "balance!",
               COUNT(l.line_id)                                        AS "entry_count!"
           FROM gl_accounts a
           LEFT JOIN gl_journal_lines l ON l.account_id = a.account_id
           LEFT JOIN gl_journal_entries e ON e.journal_id = l.journal_id
               AND e.date <= $2 AND e.status = 'posted'
           WHERE a.tenant_id = $1
           GROUP BY a.account_id, a.account_name, a.account_type
           ORDER BY a.account_type, a.account_name"#,
        tenant_id, as_of,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| PointInTimeBalance {
        account_id: r.account_id, account_name: r.account_name, account_type: r.account_type,
        as_of_date: as_of,
        balance: r.balance.to_string().parse().unwrap_or(0.0),
        entry_count: r.entry_count,
    }).collect()))
}

#[derive(Debug, Serialize)]
pub struct ChangeEvent {
    pub journal_id:    Uuid,
    pub entry_number:  String,
    pub date:          NaiveDate,
    pub narration:     String,
    pub source:        String,
    pub total_debit:   f64,
    pub total_credit:  f64,
    pub status:        String,   // posted|reversed|void - a caller doing "undo everything after
                                   // March 6" needs to know which entries are already reversed,
                                   // not just which ones exist
    pub created_at:    DateTime<Utc>,
    pub created_by:    Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct SinceQuery {
    pub since: String, // YYYY-MM-DD
}

/// "What changed after <date>" - every journal entry posted after the
/// given date, most recent first. This is the real building block for
/// "undo everything after March 6": it identifies exactly what would need
/// reversing (each entry's journal_id is the reversal_of target for a new
/// offsetting entry via the existing gl_journal_entries.reversed_by/
/// reversal_of columns) - this endpoint surfaces the list, it
/// deliberately does not perform the reversal itself (an irreversible
/// bulk-undo action needs an explicit, separate confirmation step, not a
/// GET request side effect).
pub async fn changes_since(
    State(state): State<AppState>,
    claims: Claims,
    Query(q): Query<SinceQuery>,
) -> Result<Json<Vec<ChangeEvent>>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let since = NaiveDate::parse_from_str(&q.since, "%Y-%m-%d")
        .map_err(|_| AppError::ValidationError { field: "since".to_string(), reason: "must be YYYY-MM-DD".to_string() })?;

    let rows = sqlx::query!(
        r#"SELECT journal_id, entry_number, date, narration, source, total_debit, total_credit,
                  status, created_at, created_by
           FROM gl_journal_entries
           WHERE tenant_id = $1 AND date > $2
           ORDER BY date DESC, created_at DESC"#,
        tenant_id, since,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| ChangeEvent {
        journal_id: r.journal_id, entry_number: r.entry_number, date: r.date,
        narration: r.narration, source: r.source,
        total_debit: r.total_debit.to_string().parse().unwrap_or(0.0),
        total_credit: r.total_credit.to_string().parse().unwrap_or(0.0),
        status: r.status, created_at: r.created_at, created_by: r.created_by,
    }).collect()))
}
