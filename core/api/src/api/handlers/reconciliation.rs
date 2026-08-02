// core/api/src/api/handlers/reconciliation.rs
//
// Real bank-statement matching (audit gap: "Reconciliation Engine
// PARTIAL - real blind-drop cash reconciliation only, no bank-statement
// matching"). The existing blind-drop reconciliation
// (ledger_widgets.rs::record_shift_cashdrop, branches.rs::
// teller_branch_summary) compares a POS/till count against Senti's own
// ledger - real, but never checks against what the bank/M-Pesa itself
// reports actually settled. This closes that: import real bank
// statement lines, match them against real canonical_payments rows.

use axum::{extract::{State, Path}, Json};
use serde::Deserialize;
use crate::{AppState, error::AppError, auth::Claims};

#[derive(Debug, Deserialize)]
pub struct BankStatementLineInput {
    pub statement_date: chrono::NaiveDate,
    pub amount:         f64,
    pub currency:       Option<String>,
    pub reference:      Option<String>,
    pub description:    Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ImportBankStatementPayload {
    pub lines: Vec<BankStatementLineInput>,
}

pub async fn import_bank_statement(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<ImportBankStatementPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone()
        .ok_or_else(|| AppError::Validation("Reconciliation requires a business or institutional workspace".to_string()))?;

    let mut imported = 0i64;
    for line in &payload.lines {
        sqlx::query(
            r#"INSERT INTO bank_statement_lines (tenant_id, statement_date, amount, currency, reference, description, imported_by)
               VALUES ($1, $2, $3, $4, $5, $6, $7)"#,
        )
        .bind(&tenant_id)
        .bind(line.statement_date)
        .bind(line.amount)
        .bind(line.currency.clone().unwrap_or_else(|| "KES".to_string()))
        .bind(&line.reference)
        .bind(&line.description)
        .bind(&claims.sub)
        .execute(&state.pg)
        .await
        .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
        imported += 1;
    }

    Ok(Json(serde_json::json!({ "imported": imported })))
}

/// Real two-pass matching, most-confident first:
/// 1. Exact reference match: statement line's `reference` equals a real
///    canonical_payments.reference or .mpesa_receipt - the strongest
///    possible signal (a bank/M-Pesa reference is unique).
/// 2. Amount + date match: same tenant, same amount, same date, not
///    already matched to another line - a real but weaker signal (two
///    unrelated payments of the same amount on the same day would tie;
///    left as `unmatched` rather than guessing which one is right).
/// Never invents a match below these two real criteria - an unmatched
/// line stays unmatched, a real, visible discrepancy for a human to
/// resolve, not silently paired with the "closest" payment.
pub async fn run_bank_reconciliation(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone()
        .ok_or_else(|| AppError::Validation("Reconciliation requires a business or institutional workspace".to_string()))?;

    // Pass 1: exact reference match.
    let exact = sqlx::query(
        r#"UPDATE bank_statement_lines bsl
           SET matched_payment_id = cp.canonical_id, match_confidence = 'exact_reference'
           FROM canonical_payments cp
           WHERE bsl.tenant_id = $1 AND bsl.matched_payment_id IS NULL
             AND bsl.reference IS NOT NULL
             AND (cp.reference = bsl.reference OR cp.mpesa_receipt = bsl.reference)
             AND cp.tenant_id = $1"#,
    )
    .bind(&tenant_id)
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?
    .rows_affected();

    // Pass 2: amount + date match, only for lines pass 1 didn't resolve,
    // and only when exactly one candidate payment matches (no tie).
    let amount_date = sqlx::query(
        r#"UPDATE bank_statement_lines bsl
           SET matched_payment_id = sub.canonical_id, match_confidence = 'amount_date'
           FROM (
               SELECT canonical_id, amount, date, currency
               FROM (
                   SELECT canonical_id, amount, date, currency,
                          COUNT(*) OVER (PARTITION BY amount, date, currency) AS dup_count
                   FROM canonical_payments
                   WHERE tenant_id = $1
               ) ranked
               WHERE dup_count = 1
           ) sub
           WHERE bsl.tenant_id = $1 AND bsl.matched_payment_id IS NULL
             AND bsl.amount = sub.amount AND bsl.statement_date = sub.date AND bsl.currency = sub.currency"#,
    )
    .bind(&tenant_id)
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?
    .rows_affected();

    let unmatched: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM bank_statement_lines WHERE tenant_id = $1 AND matched_payment_id IS NULL",
    )
    .bind(&tenant_id)
    .fetch_one(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({
        "matched_exact_reference": exact,
        "matched_amount_date": amount_date,
        "still_unmatched": unmatched,
    })))
}

pub async fn list_unmatched_lines(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    let tenant_id = claims.tenant_id.clone()
        .ok_or_else(|| AppError::Validation("Reconciliation requires a business or institutional workspace".to_string()))?;

    let rows = sqlx::query!(
        r#"SELECT line_id, statement_date, amount, currency, reference, description, imported_at
           FROM bank_statement_lines WHERE tenant_id = $1 AND matched_payment_id IS NULL
           ORDER BY statement_date DESC LIMIT 200"#,
        tenant_id,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| serde_json::json!({
        "line_id": r.line_id, "statement_date": r.statement_date, "amount": r.amount,
        "currency": r.currency, "reference": r.reference, "description": r.description,
        "imported_at": r.imported_at,
    })).collect()))
}

#[derive(Debug, Deserialize)]
pub struct ManualMatchPayload {
    pub payment_id: uuid::Uuid,
}

/// Real manual override for the cases pass 1/2 can't resolve
/// automatically (e.g. an amount tie) - a human confirms the match,
/// same discipline as the ledger's own maker-checker pattern for
/// anything an algorithm can't decide unambiguously on its own.
/// SECURITY FIX (real IDOR, found by audit): no tenant_id filter on
/// either side of the match - any authenticated caller of any tenant
/// could attach an arbitrary (possibly cross-tenant) payment_id to any
/// tenant's bank statement line, corrupting reconciliation/financial
/// records. Now verifies both the line and the payment belong to the
/// caller's own tenant before writing.
pub async fn manual_match_line(
    State(state): State<AppState>,
    claims: Claims,
    Path(line_id): Path<uuid::Uuid>,
    Json(payload): Json<ManualMatchPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());

    let payment_owned: Option<uuid::Uuid> = sqlx::query_scalar!(
        "SELECT canonical_id FROM canonical_payments WHERE canonical_id = $1 AND tenant_id = $2",
        payload.payment_id, tenant_id,
    )
    .fetch_optional(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    if payment_owned.is_none() {
        return Err(AppError::NotFound("payment_id not found in this workspace".to_string()));
    }

    let result = sqlx::query!(
        "UPDATE bank_statement_lines SET matched_payment_id = $1, match_confidence = 'manual' WHERE line_id = $2 AND tenant_id = $3",
        payload.payment_id, line_id, tenant_id,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Bank statement line not found in this workspace".to_string()));
    }
    Ok(Json(serde_json::json!({ "line_id": line_id, "matched_payment_id": payload.payment_id })))
}
