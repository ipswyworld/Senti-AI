// core/api/src/api/handlers/ledger_widgets.rs
//
// Task #240: wire the core widget set (plan doc section 4/6) to the
// real double-entry engine (gl_accounts/gl_journal_entries/
// gl_journal_lines, 20250100000012) instead of leaving widgets as UI
// concepts with nowhere real to post. Rather than one bespoke endpoint
// per widget, this deliberately consolidates onto a small number of
// real financial primitives — POS_GRID, DEBT_LEDGER, QUOTATION_INVOICE
// and MPESA_RECONCILE's "receive money" step are all the same ledger
// event (a sale, differing only in which asset account is debited);
// PAYROLL_VIBARUA and general expense entry are the same event too
// (an expense paid out). This matches the "AI is a ledger translator"
// principle from this project's design discussion: widgets are
// vocabulary/UI, the underlying financial primitive is one real
// engine.
//
// Every account referenced here (cash/mpesa/bank/AR/revenue/expense)
// must already exist in the tenant's gl_accounts - which #239's
// apply_template seeds automatically. A tenant that hasn't applied a
// template yet gets a clear validation error, not a silent failure or
// a fabricated account.

use axum::{Json, extract::State};
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{Postgres, Row, Transaction};
use uuid::Uuid;
use crate::{AppState, error::AppError};
use crate::auth::extractor::AuthUser;
use super::workspace_config::require_tenant;

// ── SHARED LEDGER PRIMITIVES ─────────────────────────────────

/// Resolve a GL account code to its account_id for this tenant.
/// Real, honest failure mode: if the tenant hasn't applied a template
/// (#239) yet, the account won't exist - return a clear Validation
/// error naming the missing code rather than panicking or silently
/// skipping the posting.
async fn account_id(
    tx:        &mut Transaction<'_, Postgres>,
    tenant_id: &str,
    code:      &str,
) -> Result<Uuid, AppError> {
    sqlx::query("SELECT account_id FROM gl_accounts WHERE tenant_id = $1 AND code = $2")
        .bind(tenant_id)
        .bind(code)
        .fetch_optional(&mut **tx)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?
        .ok_or_else(|| AppError::Validation(format!(
            "Account '{code}' not found for this workspace - apply a business template first \
             (POST /api/v2/workspace/apply-template) to seed your chart of accounts."
        )))?
        .try_get::<Uuid, _>("account_id")
        .map_err(|e| AppError::Internal(e.to_string()))
}

/// Maps a payment method string to the GL asset account code it posts
/// against. 'credit' is deliberately excluded here - it's handled by
/// the AR account directly at the call site since it also needs a real
/// customer entity, not just an account code.
fn payment_method_code(method: &str) -> Result<&'static str, AppError> {
    match method {
        "cash"  => Ok("1010"), // Cash on Hand
        "mpesa" => Ok("1020"), // M-Pesa Float
        "bank"  => Ok("1030"), // Bank - KCB (generic default bank account)
        other   => Err(AppError::Validation(format!(
            "Unknown payment_method '{other}' - expected 'cash', 'mpesa', or 'bank'"
        ))),
    }
}

/// Posts one balanced (debit == credit) two-line journal entry. Every
/// widget-facing endpoint below is, underneath, a call to this.
///
/// idempotency_key (task #248, offline-safety for mobile clients that
/// queue actions locally and replay them after reconnecting): when
/// Some, checked against gl_journal_entries.reference for this tenant
/// before inserting anything - a replayed queue item with the same key
/// returns the original posting instead of duplicating it. None for
/// every ledger_widgets.rs call site except record_sale, which is the
/// one action a flaky-connectivity mobile client actually queues and
/// retries.
/// Returns `(journal_id, entry_number, was_replay)`. `was_replay = true` means this call matched
/// an existing idempotency_key and returned the *original* posting without inserting anything -
/// callers that apply a side effect alongside the journal entry (e.g. adjusting a customer's
/// balance_owed) must skip that side effect when `was_replay` is true, or a retried request
/// would double-apply the side effect even though the ledger entry itself didn't double-post.
/// A computed money value (quantity x unit cost) rounded to cents, half away from zero.
fn cents_from_f64(v: f64) -> Result<Decimal, AppError> {
    Decimal::try_from(v)
        .map(senti_core::fx::to_cents)
        .map_err(|_| AppError::Validation("value is not a finite amount".to_string()))
}

/// A customer entity id from a request, as a UUID (the column type), or a 400.
fn parse_entity_id(raw: &str) -> Result<Uuid, AppError> {
    Uuid::parse_str(raw.trim())
        .map_err(|_| AppError::Validation("customer_entity_id must be a valid entity id".to_string()))
}

async fn post_journal(
    tx:              &mut Transaction<'_, Postgres>,
    tenant_id:       &str,
    narration:       &str,
    source:          &str,
    debit_acct:      Uuid,
    credit_acct:     Uuid,
    amount:          Decimal,
    idempotency_key: Option<&str>,
    // A-26: the customer (or supplier) the posting is about. Recorded on both lines so the ledger, not the
    // entity's JSONB `balance_owed`, is the source of each customer's balance (view `customer_receivables`).
    counterparty:    Option<Uuid>,
) -> Result<(Uuid, String, bool), AppError> {
    // P0-B: exact decimal money; a sub-cent amount used to be rounded silently by the NUMERIC(18,2) column.
    if amount <= Decimal::ZERO {
        return Err(AppError::Validation("amount must be a positive number".to_string()));
    }
    if amount.normalize().scale() > 2 {
        return Err(AppError::Validation("amount must have at most 2 decimal places".to_string()));
    }
    let amount = amount.to_string();

    if let Some(key) = idempotency_key {
        // One posting per (tenant, key) at a time, held until this transaction ends. Without it, two copies of a
        // request arriving together both find nothing below and both post (tests/load/money_paths_load.py).
        sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1 || chr(31) || $2, 0))")
            .bind(tenant_id)
            .bind(key)
            .execute(&mut **tx)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        let existing = sqlx::query(
            "SELECT journal_id, entry_number FROM gl_journal_entries WHERE tenant_id = $1 AND reference = $2"
        )
        .bind(tenant_id)
        .bind(key)
        .fetch_optional(&mut **tx)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

        if let Some(row) = existing {
            let journal_id: Uuid = row.try_get("journal_id").map_err(|e| AppError::Internal(e.to_string()))?;
            let entry_number: String = row.try_get("entry_number").map_err(|e| AppError::Internal(e.to_string()))?;
            return Ok((journal_id, entry_number, true));
        }
    }

    let entry_number: String = sqlx::query(
        "SELECT 'JE-' || to_char(NOW(), 'YYYYMMDDHH24MISSMS') || '-' || substr(md5(random()::text),1,4) AS n"
    )
    .fetch_one(&mut **tx)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?
    .try_get("n")
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let journal_row = sqlx::query(
        "INSERT INTO gl_journal_entries \
            (tenant_id, entry_number, date, period, narration, source, reference, total_debit, total_credit) \
         VALUES ($1, $2, CURRENT_DATE, to_char(CURRENT_DATE, 'YYYY-MM'), $3, $4, $5, $6::numeric, $6::numeric) \
         RETURNING journal_id"
    )
    .bind(tenant_id)
    .bind(&entry_number)
    .bind(narration)
    .bind(source)
    .bind(idempotency_key)
    .bind(&amount)
    .fetch_one(&mut **tx)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let journal_id: Uuid = journal_row.try_get("journal_id").map_err(|e| AppError::Internal(e.to_string()))?;

    sqlx::query(
        "INSERT INTO gl_journal_lines (journal_id, account_id, debit, credit, description, line_order, counterparty_entity_id) \
         VALUES ($1, $2, $3::numeric, 0, $4, 0, $6), ($1, $5, 0, $3::numeric, $4, 1, $6)"
    )
    .bind(journal_id)
    .bind(debit_acct)
    .bind(&amount)
    .bind(narration)
    .bind(credit_acct)
    .bind(counterparty)
    .execute(&mut **tx)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok((journal_id, entry_number, false))
}

#[derive(Debug, Serialize)]
pub struct PostingResponse {
    pub journal_id:    String,
    pub entry_number:  String,
}

// ── POS_GRID / QUOTATION_INVOICE / MPESA_RECONCILE receipt ──
// (all three are "record a sale" with a different payment_method)

#[derive(Debug, Deserialize)]
pub struct RecordSaleRequest {
    #[serde(with = "senti_core::ledger::money")]
    pub amount:             Decimal,
    pub payment_method:     String, // 'cash' | 'mpesa' | 'bank' | 'credit'
    pub description:        Option<String>,
    /// Required when payment_method == 'credit' - the real
    /// business_entities row (entity_type should be a customer/debtor
    /// record) whose Kitabu cha Madeni balance this sale adds to.
    pub customer_entity_id: Option<String>,
    /// Optional client-generated key (task #248). A mobile client that
    /// queued this sale offline and is now replaying it after
    /// reconnecting sends the same key it used the first time; a
    /// second POST with the same key returns the original posting
    /// instead of double-recording the sale.
    pub idempotency_key:    Option<String>,
}

pub async fn record_sale(
    State(state): State<AppState>,
    auth:         AuthUser,
    Json(req):    Json<RecordSaleRequest>,
) -> Result<Json<PostingResponse>, AppError> {
    let tenant_id = require_tenant(&auth)?;
    super::workspace_config::require_not_frozen(&state.pg, tenant_id).await?;
    let narration = req.description.clone().unwrap_or_else(|| "Sale".to_string());

    let mut tx = state.pg.begin().await.map_err(|e| AppError::Internal(e.to_string()))?;

    let debit_acct = if req.payment_method == "credit" {
        let customer_id = req.customer_entity_id.as_deref()
            .ok_or_else(|| AppError::Validation("customer_entity_id is required for credit sales".to_string()))?;

        let exists = sqlx::query(
            "SELECT 1 FROM business_entities WHERE id = $1::uuid AND tenant_id = $2"
        )
        .bind(customer_id)
        .bind(tenant_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
        if exists.is_none() {
            return Err(AppError::Validation("customer_entity_id does not belong to this workspace".to_string()));
        }

        account_id(&mut tx, tenant_id, "1040").await? // Accounts Receivable
    } else {
        let code = payment_method_code(&req.payment_method)?;
        account_id(&mut tx, tenant_id, code).await?
    };

    let credit_acct = account_id(&mut tx, tenant_id, "4010").await?; // Sales Revenue

    // A credit sale is a receivable from this customer; cash/M-Pesa sales have no counterparty to track.
    let sale_counterparty = if req.payment_method == "credit" {
        req.customer_entity_id.as_deref().map(parse_entity_id).transpose()?
    } else {
        None
    };
    let (journal_id, entry_number, was_replay) = post_journal(
        &mut tx, tenant_id, &narration, "pos", debit_acct, credit_acct, req.amount,
        req.idempotency_key.as_deref(), sale_counterparty,
    ).await?;

    if req.payment_method == "credit" && !was_replay {
        let customer_id = req.customer_entity_id.as_deref().ok_or_else(|| {
            AppError::Validation("customer_entity_id is required for a credit sale".to_string())
        })?;
        sqlx::query(
            "UPDATE business_entities SET \
                custom_attributes = jsonb_set( \
                    custom_attributes, '{balance_owed}', \
                    to_jsonb(COALESCE((custom_attributes->>'balance_owed')::numeric, 0) + $3::numeric) \
                ), \
                updated_at = NOW() \
             WHERE id = $1::uuid AND tenant_id = $2"
        )
        .bind(customer_id)
        .bind(tenant_id)
        .bind(req.amount.to_string())
        .execute(&mut *tx)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    }

    tx.commit().await.map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(PostingResponse { journal_id: journal_id.to_string(), entry_number }))
}

// ── DEBT_LEDGER: record a payment against an existing Madeni balance ─

#[derive(Debug, Deserialize)]
pub struct RecordDebtPaymentRequest {
    #[serde(with = "senti_core::ledger::money")]
    pub amount:             Decimal,
    pub payment_method:     String, // 'cash' | 'mpesa' | 'bank'
    pub customer_entity_id: String,
    /// Optional client-generated key (same pattern as record_sale, task #248) - a retried POST
    /// with the same key returns the original posting instead of double-recording the payment
    /// and double-decrementing the customer's balance_owed.
    pub idempotency_key:    Option<String>,
}

pub async fn record_debt_payment(
    State(state): State<AppState>,
    auth:         AuthUser,
    Json(req):    Json<RecordDebtPaymentRequest>,
) -> Result<Json<PostingResponse>, AppError> {
    let tenant_id = require_tenant(&auth)?;
    super::workspace_config::require_not_frozen(&state.pg, tenant_id).await?;

    let mut tx = state.pg.begin().await.map_err(|e| AppError::Internal(e.to_string()))?;

    let debit_code = payment_method_code(&req.payment_method)?;
    let debit_acct  = account_id(&mut tx, tenant_id, debit_code).await?;
    let credit_acct = account_id(&mut tx, tenant_id, "1040").await?; // Accounts Receivable

    let narration = format!("Madeni payment received ({})", req.payment_method);
    let payer = parse_entity_id(&req.customer_entity_id)?;
    let (journal_id, entry_number, was_replay) = post_journal(
        &mut tx, tenant_id, &narration, "debt_payment", debit_acct, credit_acct, req.amount,
        req.idempotency_key.as_deref(), Some(payer),
    ).await?;

    if !was_replay {
        let updated = sqlx::query(
            "UPDATE business_entities SET \
                custom_attributes = jsonb_set( \
                    custom_attributes, '{balance_owed}', \
                    to_jsonb(GREATEST(COALESCE((custom_attributes->>'balance_owed')::numeric, 0) - $3::numeric, 0)) \
                ), \
                updated_at = NOW() \
             WHERE id = $1::uuid AND tenant_id = $2"
        )
        .bind(&req.customer_entity_id)
        .bind(tenant_id)
        .bind(req.amount.to_string())
        .execute(&mut *tx)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

        if updated.rows_affected() == 0 {
            return Err(AppError::Validation("customer_entity_id does not belong to this workspace".to_string()));
        }
    }

    tx.commit().await.map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(PostingResponse { journal_id: journal_id.to_string(), entry_number }))
}

// ── PAYROLL_VIBARUA / general expense payout ─────────────────

#[derive(Debug, Deserialize)]
pub struct RecordExpenseRequest {
    #[serde(with = "senti_core::ledger::money")]
    pub amount:              Decimal,
    pub payment_method:      String,        // 'cash' | 'mpesa' | 'bank'
    /// GL expense account code, e.g. '5110' Salaries and Wages,
    /// '5020' Direct Labour (vibarua/casual/piece-rate), '5023' Fuel
    /// (matatu template), etc. Defaults to '5100' Operating Expenses
    /// (the universal catch-all) if omitted.
    pub expense_account_code: Option<String>,
    pub description:          Option<String>,
    /// Optional client-generated key (same pattern as record_sale, task #248) - a retried POST
    /// with the same key returns the original posting instead of double-recording the expense.
    pub idempotency_key:      Option<String>,
}

pub async fn record_expense(
    State(state): State<AppState>,
    auth:         AuthUser,
    Json(req):    Json<RecordExpenseRequest>,
) -> Result<Json<PostingResponse>, AppError> {
    let tenant_id = require_tenant(&auth)?;
    super::workspace_config::require_not_frozen(&state.pg, tenant_id).await?;
    let expense_code = req.expense_account_code.as_deref().unwrap_or("5100");
    let narration = req.description.clone().unwrap_or_else(|| "Expense".to_string());

    let mut tx = state.pg.begin().await.map_err(|e| AppError::Internal(e.to_string()))?;

    let debit_acct  = account_id(&mut tx, tenant_id, expense_code).await?;
    let credit_code = payment_method_code(&req.payment_method)?;
    let credit_acct = account_id(&mut tx, tenant_id, credit_code).await?;

    let (journal_id, entry_number, _was_replay) = post_journal(
        &mut tx, tenant_id, &narration, "expense", debit_acct, credit_acct, req.amount,
        req.idempotency_key.as_deref(), None,
    ).await?;

    tx.commit().await.map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(PostingResponse { journal_id: journal_id.to_string(), entry_number }))
}

// ── STOCK_COUNTER: adjust inventory quantity ─────────────────

#[derive(Debug, Deserialize)]
pub struct AdjustStockRequest {
    pub entity_id:      String,
    pub quantity_delta: f64,             // negative = sold/used/wasted, positive = restocked
    pub reason:         String,          // 'restock' | 'sale' | 'wastage' | 'correction'
    /// Required for 'wastage' (to value the write-off) and 'restock'
    /// with a payment_method (to value the purchase). Falls back to
    /// the entity's own unit_price if omitted.
    pub unit_cost:       Option<f64>,
    /// Only meaningful for 'restock' - if provided, also posts a real
    /// purchase journal entry (debit Inventory, credit payment
    /// account); if omitted, the stock count still updates but nothing
    /// posts to the ledger (e.g. a manual correction).
    pub payment_method:  Option<String>,
    /// Optimistic lock (A-24): the `version` the client last saw for this item (returned by every adjustment).
    /// If it is no longer current the request is refused with 409 instead of applying a change based on stale data.
    /// Omit it to keep the previous last-writer-wins behaviour (the row lock still prevents lost updates).
    pub expected_version: Option<i64>,
    /// Optional client-generated key. Unlike record_sale/record_debt_payment/record_expense
    /// (which only need to guard the journal entry), a retried adjust_stock would also
    /// double-apply the quantity_delta itself - so this uses the generic idempotency_keys
    /// mechanism (idempotency.rs) to guard the whole request, not just post_journal's call.
    pub idempotency_key: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AdjustStockResponse {
    pub entity_id:     String,
    pub new_quantity:  f64,
    pub journal_id:    Option<String>,
    pub entry_number:  Option<String>,
    /// The item's version after this change; send it back as `expected_version` next time.
    pub version:       i64,
}

pub async fn adjust_stock(
    State(state): State<AppState>,
    auth:         AuthUser,
    Json(req):    Json<AdjustStockRequest>,
) -> Result<(axum::http::StatusCode, Json<serde_json::Value>), AppError> {
    let tenant_id = require_tenant(&auth)?;
    super::workspace_config::require_not_frozen(&state.pg, tenant_id).await?;

    // Real gap: unlike the journal-only endpoints above, a retry here would double-apply
    // quantity_delta itself, not just double-post a journal entry - so this guards the whole
    // request via the generic idempotency_keys mechanism rather than post_journal's local check.
    let idem_key = req.idempotency_key.as_deref().map(|k| crate::idempotency::scoped(tenant_id, k));
    if let Some(key) = &idem_key {
        match crate::idempotency::begin(&state.pg, "ledger.adjust_stock", key).await.map_err(AppError::Internal)? {
            crate::idempotency::Outcome::Replay(status, body) => return Ok((status, Json(body))),
            crate::idempotency::Outcome::Conflict => return Err(AppError::Conflict(
                "A request with this idempotency key is already being processed".to_string()
            )),
            crate::idempotency::Outcome::Proceed => {}
        }
    }

    let result = adjust_stock_inner(&state, tenant_id, &req).await;

    if let Some(key) = &idem_key {
        match &result {
            Ok(resp) => {
                let body = serde_json::to_value(resp).unwrap_or(serde_json::Value::Null);
                crate::idempotency::complete(&state.pg, "ledger.adjust_stock", key, axum::http::StatusCode::OK, &body).await;
            }
            Err(_) => {
                crate::idempotency::abandon(&state.pg, "ledger.adjust_stock", key).await;
            }
        }
    }

    let resp = result?;
    Ok((axum::http::StatusCode::OK, Json(serde_json::to_value(resp).unwrap_or(serde_json::Value::Null))))
}

async fn adjust_stock_inner(
    state:     &AppState,
    tenant_id: &str,
    req:       &AdjustStockRequest,
) -> Result<AdjustStockResponse, AppError> {
    let mut tx = state.pg.begin().await.map_err(|e| AppError::Internal(e.to_string()))?;

    let row = sqlx::query(
        // FOR UPDATE: this is read-modify-write on the stock quantity. Without the row lock two concurrent
        // adjustments both read the same quantity and the second write silently discards the first (lost update).
        "SELECT custom_attributes, unit_price, version FROM business_entities WHERE id = $1::uuid AND tenant_id = $2 FOR UPDATE"
    )
    .bind(&req.entity_id)
    .bind(tenant_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::NotFound("Inventory entity not found in this workspace".to_string()))?;

    let existing: serde_json::Value = row.try_get("custom_attributes").map_err(|e| AppError::Internal(e.to_string()))?;
    let entity_unit_price = row.try_get::<Option<sqlx::types::BigDecimal>, _>("unit_price")
        .unwrap_or(None)
        .and_then(|d| d.to_string().parse::<f64>().ok());

    let current_version: i64 = row.try_get("version").map_err(|e| AppError::Internal(e.to_string()))?;
    if let Some(expected) = req.expected_version {
        if expected != current_version {
            return Err(AppError::Conflict(format!(
                "This item changed since you loaded it (you had version {expected}, it is now {current_version}). Reload and try again."
            )));
        }
    }
    let current_qty = existing.get("quantity").and_then(|v| v.as_f64()).unwrap_or(0.0);
    let new_qty = current_qty + req.quantity_delta;

    let updated_row = sqlx::query(
        "UPDATE business_entities SET \
            custom_attributes = jsonb_set(custom_attributes, '{quantity}', to_jsonb($3::float8)), \
            updated_at = NOW() \
         WHERE id = $1::uuid AND tenant_id = $2 \
         RETURNING id"
    )
    .bind(&req.entity_id)
    .bind(tenant_id)
    .bind(new_qty)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;
    let _: Uuid = updated_row.try_get("id").map_err(|e| AppError::Internal(e.to_string()))?;

    let unit_cost = req.unit_cost.or(entity_unit_price);
    // The whole request (including this posting) is already guarded by adjust_stock's outer
    // idempotency wrapper, so post_journal doesn't need its own key here - `None` is correct,
    // not a gap.
    let mut posting: Option<(Uuid, String, bool)> = None;

    if req.reason == "wastage" && req.quantity_delta < 0.0 {
        let cost = unit_cost.ok_or_else(|| AppError::Validation(
            "unit_cost is required to value a wastage write-off (or set unit_price on the entity)".to_string()
        ))?;
        let value = cents_from_f64(req.quantity_delta.abs() * cost)?;

        // Try the tenant's own industry-specific wastage/shrinkage
        // account first (seeded per-template by #239); fall back to
        // the universal Cost of Goods Sold if this tenant's template
        // doesn't have a dedicated one.
        let wastage_codes = ["5015", "5016", "5017", "5019", "5021", "5022", "5026"];
        let mut debit_acct = None;
        for code in wastage_codes {
            if let Ok(id) = account_id(&mut tx, tenant_id, code).await {
                debit_acct = Some(id);
                break;
            }
        }
        let debit_acct = match debit_acct {
            Some(id) => id,
            None => account_id(&mut tx, tenant_id, "5010").await?, // Cost of Goods Sold fallback
        };
        let credit_acct = account_id(&mut tx, tenant_id, "1050").await?; // Inventory

        posting = Some(post_journal(
            &mut tx, tenant_id, "Stock wastage write-off", "stock_adjustment", debit_acct, credit_acct, value, None, None,
        ).await?);
    } else if req.reason == "restock" && req.quantity_delta > 0.0 {
        if let Some(method) = &req.payment_method {
            let cost = unit_cost.ok_or_else(|| AppError::Validation(
                "unit_cost is required to post a restock purchase".to_string()
            ))?;
            let value = cents_from_f64(req.quantity_delta * cost)?;
            let debit_acct  = account_id(&mut tx, tenant_id, "1050").await?; // Inventory
            let credit_code = payment_method_code(method)?;
            let credit_acct = account_id(&mut tx, tenant_id, credit_code).await?;

            posting = Some(post_journal(
                &mut tx, tenant_id, "Stock restock purchase", "stock_adjustment", debit_acct, credit_acct, value, None, None,
            ).await?);
        }
    }

    tx.commit().await.map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(AdjustStockResponse {
        entity_id:    req.entity_id.clone(),
        new_quantity: new_qty,
        journal_id:   posting.as_ref().map(|(id, _, _)| id.to_string()),
        entry_number: posting.map(|(_, n, _)| n),
        version:      current_version + 1, // the trigger bumped it by exactly one
    })
}

// ── SHIFT_CASHDROP: blind cash reconciliation ────────────────

#[derive(Debug, Deserialize)]
pub struct ShiftCashdropRequest {
    #[serde(with = "senti_core::ledger::money")]
    pub counted_amount: Decimal,
    pub operator:       Option<String>,
    /// ISO8601 timestamp to reconcile from; defaults to the start of
    /// today (server time) if omitted.
    pub since:          Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Serialize)]
pub struct ShiftCashdropResponse {
    pub expected_amount: f64,
    pub counted_amount:  f64,
    pub variance:        f64,
    pub reconciliation_id: String,
}

/// Real "blind drop" pattern (plan doc section 5/9): the cashier counts
/// physical cash without being shown the system total first (that's a
/// client-side UX concern - this endpoint just computes and records the
/// comparison once both numbers exist). Expected cash is the real sum
/// of every 'pos' journal entry's debit against the Cash on Hand
/// account since the reconciliation window started - not a fabricated
/// or estimated figure.
pub async fn record_shift_cashdrop(
    State(state): State<AppState>,
    auth:         AuthUser,
    Json(req):    Json<ShiftCashdropRequest>,
) -> Result<Json<ShiftCashdropResponse>, AppError> {
    let tenant_id = require_tenant(&auth)?;
    super::workspace_config::require_not_frozen(&state.pg, tenant_id).await?;
    let since = req.since.unwrap_or_else(|| {
        let now = chrono::Utc::now();
        now.date_naive().and_time(chrono::NaiveTime::MIN).and_utc()
    });

    let mut tx = state.pg.begin().await.map_err(|e| AppError::Internal(e.to_string()))?;

    let cash_acct = account_id(&mut tx, tenant_id, "1010").await?;

    let expected_row = sqlx::query(
        "SELECT COALESCE(SUM(l.debit), 0)::text AS total \
         FROM gl_journal_lines l \
         JOIN gl_journal_entries j ON j.journal_id = l.journal_id \
         WHERE j.tenant_id = $1 AND j.source = 'pos' AND l.account_id = $2 AND j.created_at >= $3"
    )
    .bind(tenant_id)
    .bind(cash_acct)
    .bind(since)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    // P0-B: summed and compared exactly; returned as JSON numbers so the response shape is unchanged.
    let expected_text: String = expected_row.try_get("total").map_err(|e| AppError::Internal(e.to_string()))?;
    let expected_exact: Decimal = expected_text.parse().map_err(|e| AppError::Internal(format!("expected total: {e}")))?;
    let variance_exact = req.counted_amount - expected_exact;
    let expected_amount = expected_exact.to_f64().unwrap_or_default();
    let variance = variance_exact.to_f64().unwrap_or_default();

    let custom_attributes = serde_json::json!({
        "expected": expected_amount,
        "counted": req.counted_amount.to_f64().unwrap_or_default(),
        "variance": variance,
        "operator": req.operator,
        "since": since,
    });

    let row = sqlx::query(
        "INSERT INTO business_entities (tenant_id, entity_type, display_name, custom_attributes) \
         VALUES ($1, 'SHIFT_RECONCILIATION', $2, $3) \
         RETURNING id"
    )
    .bind(tenant_id)
    .bind(format!("Cash drop {}", chrono::Utc::now().format("%Y-%m-%d %H:%M")))
    .bind(&custom_attributes)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let reconciliation_id: Uuid = row.try_get("id").map_err(|e| AppError::Internal(e.to_string()))?;

    tx.commit().await.map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(ShiftCashdropResponse {
        expected_amount,
        counted_amount: req.counted_amount.to_f64().unwrap_or_default(),
        variance,
        reconciliation_id: reconciliation_id.to_string(),
    }))
}
