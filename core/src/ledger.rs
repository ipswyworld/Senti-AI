// core/src/ledger.rs
// Deterministic Financial Ledger Subsystem

use serde::{Deserialize, Serialize};
use sqlx::{PgPool, Row};
use uuid::Uuid;
use chrono::NaiveDate;
use senti_chronos::Chronos;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JournalEntryRequest {
    pub tenant_id:  String,
    pub date:       NaiveDate,
    pub narration:  String,
    pub lines:      Vec<JournalLineRequest>,
    pub source:     String,
    pub source_id:  Option<String>,
    pub reference:  Option<String>,
    pub created_by: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JournalLineRequest {
    pub account_code: String,
    /// Debit/credit amounts, in `currency` (Layer 9 #111) — converted
    /// to the base currency (core::fx::BASE_CURRENCY, "KES" today)
    /// before posting; gl_account_balances stays base-currency-only,
    /// same as before this change, since every consumer of it already
    /// assumes that.
    pub debit:        f64,
    pub credit:       f64,
    pub description:  Option<String>,
    /// Defaults to the base currency when omitted, so every existing
    /// caller that never set this keeps behaving exactly as before —
    /// zero-conversion, rate 1.0, and no data loss on the already-real
    /// single-currency path this session confirmed was the only one in
    /// use.
    #[serde(default = "default_currency")]
    pub currency:     String,
}

fn default_currency() -> String { crate::fx::BASE_CURRENCY.to_string() }

pub async fn post_journal_entry(pg: &PgPool, req: JournalEntryRequest) -> Result<Uuid, String> {
    // 0. Convert every line to the base currency (core::fx) before the
    // balance check — a multi-currency journal (e.g. a USD line and a
    // KES line covering the same real transaction) must balance in base
    // currency, not in whatever mixed units the caller entered lines in.
    // Real conversion, not a placeholder: unrecognized currencies come
    // back unconverted with rate 1.0 and are surfaced in the error the
    // same way an out-of-balance entry already is, rather than silently
    // posting a wrong number.
    let mut converted_lines: Vec<(JournalLineRequest, f64, f64, f64)> = Vec::with_capacity(req.lines.len());
    for line in &req.lines {
        let (converted_debit, debit_rate, debit_recognized) = crate::fx::convert_to_base(line.debit, &line.currency);
        let (converted_credit, credit_rate, credit_recognized) = crate::fx::convert_to_base(line.credit, &line.currency);
        if !debit_recognized && !credit_recognized && line.currency.to_uppercase() != crate::fx::BASE_CURRENCY {
            return Err(format!(
                "Journal line for account '{}' uses unrecognized currency '{}' — no conversion rate available",
                line.account_code, line.currency
            ));
        }
        // debit_rate == credit_rate always (same currency, same
        // conversion call) — kept as one value per line.
        converted_lines.push((line.clone(), converted_debit, converted_credit, debit_rate.max(credit_rate)));
    }

    // 1. Double-entry balance check (in base currency, post-conversion)
    let total_debit: f64 = converted_lines.iter().map(|(_, d, _, _)| *d).sum();
    let total_credit: f64 = converted_lines.iter().map(|(_, _, c, _)| *c).sum();

    if (total_debit - total_credit).abs() > 0.001 {
        return Err(format!(
            "Journal entry out of balance: debit={} credit={} diff={}",
            total_debit, total_credit, (total_debit - total_credit).abs()
        ));
    }
    if total_debit <= 0.001 {
        return Err("Journal entry has zero value - nothing to post".to_string());
    }

    let tenant_uuid = Uuid::parse_str(&req.tenant_id)
        .map_err(|e| format!("Invalid tenant_id format: {}", e))?;

    let period = req.date.format("%Y-%m").to_string();
    let journal_id = Uuid::new_v4();

    // 2. Generate entry number (JNL-xxxxxx)
    let count_row: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM gl_journal_entries WHERE tenant_id = $1"
    )
    .bind(tenant_uuid)
    .fetch_one(pg)
    .await
    .map_err(|e| format!("Database count error: {}", e))?;

    let count = count_row.0;
    let entry_number = format!("JNL-{:06}", count + 1);

    // 3. Insert and update balances inside transaction
    let mut tx = pg.begin()
        .await
        .map_err(|e| format!("Failed to begin transaction: {}", e))?;

    // Insert Entry
    let source_uuid = req.source_id.as_ref()
        .and_then(|id| Uuid::parse_str(id).ok());

    sqlx::query(
        r#"INSERT INTO gl_journal_entries
           (journal_id, tenant_id, entry_number, date, period, narration,
            reference, source, source_id, total_debit, total_credit,
            status, created_by)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, 'posted', $12)"#,
    )
    .bind(journal_id)
    .bind(tenant_uuid)
    .bind(&entry_number)
    .bind(req.date)
    .bind(&period)
    .bind(&req.narration)
    .bind(req.reference)
    .bind(&req.source)
    .bind(source_uuid)
    .bind(total_debit)
    .bind(total_credit)
    .bind(req.created_by)
    .execute(&mut *tx)
    .await
    .map_err(|e| format!("Failed to insert journal entry: {}", e))?;

    // Insert Lines and Update Materialized Balances — iterates the
    // converted_lines built in step 0, so debit/credit stored here are
    // always base-currency, with the real original amount/currency/rate
    // preserved alongside for audit.
    for (i, (ln, converted_debit, converted_credit, rate)) in converted_lines.iter().enumerate() {
        // Retrieve account ID
        let account_row: Option<(Uuid,)> = sqlx::query_as(
            "SELECT account_id FROM gl_accounts WHERE tenant_id = $1 AND code = $2"
        )
        .bind(tenant_uuid)
        .bind(&ln.account_code)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| format!("Database account check error: {}", e))?;

        let account_id = match account_row {
            Some(acc) => acc.0,
            None => return Err(format!("Account code not found: {}", ln.account_code)),
        };

        // Insert Line
        sqlx::query(
            r#"INSERT INTO gl_journal_lines
               (journal_id, account_id, debit, credit, description, line_order, original_currency, original_amount, fx_rate_to_base)
               VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)"#,
        )
        .bind(journal_id)
        .bind(account_id)
        .bind(converted_debit)
        .bind(converted_credit)
        .bind(ln.description.as_ref().unwrap_or(&req.narration))
        .bind(i as i32)
        .bind(ln.currency.to_uppercase())
        .bind(if ln.debit > 0.0 { ln.debit } else { ln.credit })
        .bind(rate)
        .execute(&mut *tx)
        .await
        .map_err(|e| format!("Failed to insert journal line: {}", e))?;

        // Update Materialized Balances
        sqlx::query(
            r#"INSERT INTO gl_account_balances
               (tenant_id, account_id, period, total_debit, total_credit, closing_balance)
               VALUES ($1, $2, $3, $4, $5, $6)
               ON CONFLICT (account_id, period) DO UPDATE SET
                   total_debit     = gl_account_balances.total_debit  + EXCLUDED.total_debit,
                   total_credit    = gl_account_balances.total_credit + EXCLUDED.total_credit,
                   closing_balance = gl_account_balances.closing_balance + ($4 - $5),
                   updated_at      = NOW()"#,
        )
        .bind(tenant_uuid)
        .bind(account_id)
        .bind(&period)
        .bind(converted_debit)
        .bind(converted_credit)
        .bind(converted_debit - converted_credit)
        .execute(&mut *tx)
        .await
        .map_err(|e| format!("Failed to update account balance: {}", e))?;
    }

    tx.commit()
        .await
        .map_err(|e| format!("Failed to commit transaction: {}", e))?;

    Ok(journal_id)
}

pub async fn reverse_journal_entry(
    pg: &PgPool,
    original_id: Uuid,
    reason: &str,
    created_by: Option<String>,
) -> Result<Uuid, String> {
    // 1. Fetch original entry
    let original_row = sqlx::query(
        "SELECT tenant_id, entry_number FROM gl_journal_entries WHERE journal_id = $1 AND status = 'posted'"
    )
    .bind(original_id)
    .fetch_optional(pg)
    .await
    .map_err(|e| format!("Database original fetch error: {}", e))?;

    let original_row = match original_row {
        Some(o) => o,
        None => return Err(format!("Original journal entry {} not found or not posted", original_id)),
    };

    let tenant_uuid: Uuid = original_row.get("tenant_id");
    let entry_number: String = original_row.get("entry_number");

    // 2. Fetch original lines
    let lines_rows = sqlx::query(
        r#"SELECT ga.code as account_code, jl.debit, jl.credit, jl.description
           FROM gl_journal_lines jl
           JOIN gl_accounts ga ON ga.account_id = jl.account_id
           WHERE jl.journal_id = $1"#,
    )
    .bind(original_id)
    .fetch_all(pg)
    .await
    .map_err(|e| format!("Database lines fetch error: {}", e))?;

    // 3. Swap debits and credits for reversal
    let reversal_lines: Vec<JournalLineRequest> = lines_rows.into_iter().map(|ln| {
        let account_code: String = ln.get("account_code");
        let debit: f64 = ln.get::<Option<f64>, _>("debit").unwrap_or(0.0);
        let credit: f64 = ln.get::<Option<f64>, _>("credit").unwrap_or(0.0);
        let description: Option<String> = ln.get("description");

        JournalLineRequest {
            account_code,
            debit:        credit,
            credit:       debit,
            description:  Some(format!("Reversal: {}", description.unwrap_or_default())),
            // gl_journal_lines.debit/credit are always already
            // base-currency (post-conversion) amounts — reversing them
            // 1:1 in the base currency is correct regardless of what
            // currency the original line was entered in, so this is
            // deliberately BASE_CURRENCY, not a re-read of the original
            // line's original_currency column.
            currency:     crate::fx::BASE_CURRENCY.to_string(),
        }
    }).collect();

    // 4. Post reversal entry
    let reversal_req = JournalEntryRequest {
        tenant_id:  tenant_uuid.to_string(),
        date:       Chronos.convert_timezone(Chronos.utc_now(), "Africa/Nairobi")
            .map(|dt| dt.date_naive())
            .unwrap_or_else(|_| Chronos.utc_now().date_naive()),
        narration:  format!("Reversal of {}: {}", entry_number, reason),
        lines:      reversal_lines,
        source:     "reversal".to_string(),
        source_id:  Some(original_id.to_string()),
        reference:  None,
        created_by,
    };

    let reversal_id = post_journal_entry(pg, reversal_req).await?;

    // 5. Update original status
    sqlx::query(
        "UPDATE gl_journal_entries SET status = 'reversed', reversed_by = $1 WHERE journal_id = $2"
    )
    .bind(reversal_id)
    .bind(original_id)
    .execute(pg)
    .await
    .map_err(|e| format!("Failed to update original journal entry status: {}", e))?;

    Ok(reversal_id)
}
