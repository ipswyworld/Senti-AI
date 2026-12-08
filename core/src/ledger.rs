// core/src/ledger.rs
// Deterministic Financial Ledger Subsystem

use std::str::FromStr;

use rust_decimal::Decimal;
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
    ///
    /// P0-B (audit 2026-12-08): exact decimals, not f64. JSON numbers and numeric strings are both accepted and
    /// parsed from their decimal text, so 1234.56 is exactly 1234.56.
    #[serde(with = "money")]
    pub debit:        Decimal,
    #[serde(with = "money")]
    pub credit:       Decimal,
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

/// Serde for money: serialize as a decimal string (no float round trip); deserialize from a JSON number or string.
pub mod money {
    use std::str::FromStr;

    use rust_decimal::Decimal;
    use serde::{de::Error, Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(v: &Decimal, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&v.to_string())
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Decimal, D::Error> {
        match serde_json::Value::deserialize(d)? {
            // serde_json prints a number in its shortest exact form ("1234.56"), so this is the typed decimal
            serde_json::Value::Number(n) => {
                let text = n.to_string();
                Decimal::from_str(&text).or_else(|_| Decimal::from_scientific(&text)).map_err(D::Error::custom)
            }
            serde_json::Value::String(t) => Decimal::from_str(t.trim()).map_err(D::Error::custom),
            serde_json::Value::Null => Ok(Decimal::ZERO),
            other => Err(D::Error::custom(format!("expected a money amount, got {other}"))),
        }
    }
}

/// A journal line converted to the base currency: (line, debit, credit, rate).
pub type ConvertedLine = (JournalLineRequest, Decimal, Decimal, Decimal);

/// Validate and convert every line, then check double entry EXACTLY: after converting and rounding each line to
/// cents, total debits must equal total credits to the cent. The f64 version summed floats and allowed a 0.001
/// difference, which hid one-cent imbalances on large amounts (f64 cannot hold every cent above about 2^53/100) and
/// accepted sub-cent inputs that the NUMERIC(18,2) columns then rounded silently.
pub fn validate_and_convert(lines: &[JournalLineRequest]) -> Result<(Vec<ConvertedLine>, Decimal), String> {
    let mut converted = Vec::with_capacity(lines.len());
    for line in lines {
        if line.debit.is_sign_negative() || line.credit.is_sign_negative() {
            return Err(format!("Journal line for account '{}' has a negative amount", line.account_code));
        }
        if !line.debit.is_zero() && !line.credit.is_zero() {
            return Err(format!("Journal line for account '{}' has both a debit and a credit", line.account_code));
        }
        let upper = line.currency.to_uppercase();
        let is_base = upper == crate::fx::BASE_CURRENCY || upper == "KSH";
        if is_base && (line.debit.normalize().scale() > 2 || line.credit.normalize().scale() > 2) {
            return Err(format!(
                "Journal line for account '{}' has an amount with more than 2 decimal places", line.account_code
            ));
        }
        let (debit, debit_rate, debit_recognized) = crate::fx::convert_to_base(line.debit, &line.currency);
        let (credit, credit_rate, credit_recognized) = crate::fx::convert_to_base(line.credit, &line.currency);
        if !debit_recognized && !credit_recognized && !is_base {
            return Err(format!(
                "Journal line for account '{}' uses unrecognized currency '{}' — no conversion rate available",
                line.account_code, line.currency
            ));
        }
        converted.push((line.clone(), crate::fx::to_cents(debit), crate::fx::to_cents(credit), debit_rate.max(credit_rate)));
    }
    let total_debit: Decimal = converted.iter().map(|(_, d, _, _)| *d).sum();
    let total_credit: Decimal = converted.iter().map(|(_, _, c, _)| *c).sum();
    if total_debit != total_credit {
        return Err(format!(
            "Journal entry out of balance: debit={} credit={} diff={}",
            total_debit, total_credit, (total_debit - total_credit).abs()
        ));
    }
    if total_debit <= Decimal::ZERO {
        return Err("Journal entry has zero value - nothing to post".to_string());
    }
    Ok((converted, total_debit))
}

pub async fn post_journal_entry(pg: &PgPool, req: JournalEntryRequest) -> Result<Uuid, String> {
    // 0. Convert every line to the base currency (core::fx) before the
    // balance check — a multi-currency journal (e.g. a USD line and a
    // KES line covering the same real transaction) must balance in base
    // currency, not in whatever mixed units the caller entered lines in.
    // Real conversion, not a placeholder: unrecognized currencies come
    // back unconverted with rate 1.0 and are surfaced in the error the
    // same way an out-of-balance entry already is, rather than silently
    // posting a wrong number.
    let (converted_lines, total_debit) = validate_and_convert(&req.lines)?;
    let total_credit = total_debit;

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
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10::numeric, $11::numeric, 'posted', $12)"#,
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
    .bind(total_debit.to_string())
    .bind(total_credit.to_string())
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
               VALUES ($1, $2, $3::numeric, $4::numeric, $5, $6, $7, $8::numeric, $9::numeric)"#,
        )
        .bind(journal_id)
        .bind(account_id)
        .bind(converted_debit.to_string())
        .bind(converted_credit.to_string())
        .bind(ln.description.as_ref().unwrap_or(&req.narration))
        .bind(i as i32)
        .bind(ln.currency.to_uppercase())
        .bind(if ln.debit > Decimal::ZERO { ln.debit } else { ln.credit }.to_string())
        .bind(rate.to_string())
        .execute(&mut *tx)
        .await
        .map_err(|e| format!("Failed to insert journal line: {}", e))?;

        // Update Materialized Balances
        sqlx::query(
            r#"INSERT INTO gl_account_balances
               (tenant_id, account_id, period, total_debit, total_credit, closing_balance)
               VALUES ($1, $2, $3, $4::numeric, $5::numeric, $6::numeric)
               ON CONFLICT (account_id, period) DO UPDATE SET
                   total_debit     = gl_account_balances.total_debit  + EXCLUDED.total_debit,
                   total_credit    = gl_account_balances.total_credit + EXCLUDED.total_credit,
                   closing_balance = gl_account_balances.closing_balance + ($4::numeric - $5::numeric),
                   updated_at      = NOW()"#,
        )
        .bind(tenant_uuid)
        .bind(account_id)
        .bind(&period)
        .bind(converted_debit.to_string())
        .bind(converted_credit.to_string())
        .bind((*converted_debit - *converted_credit).to_string())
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
        r#"SELECT ga.code as account_code, jl.debit::text AS debit, jl.credit::text AS credit, jl.description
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
        // Read as text and parsed exactly (reading NUMERIC as f64 is both lossy and refused by sqlx at run time).
        let parse = |col: &str| ln.get::<Option<String>, _>(col)
            .and_then(|t| Decimal::from_str(&t).ok())
            .unwrap_or(Decimal::ZERO);
        let debit = parse("debit");
        let credit = parse("credit");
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

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    fn line(code: &str, debit: &str, credit: &str) -> JournalLineRequest {
        JournalLineRequest {
            account_code: code.into(),
            debit: Decimal::from_str(debit).unwrap(),
            credit: Decimal::from_str(credit).unwrap(),
            description: None,
            currency: "KES".into(),
        }
    }

    #[test]
    fn ten_lines_of_0_10_balance_one_shilling_exactly() {
        // f64: 0.1 summed ten times is 0.9999999999999999, not 1.0
        let mut lines: Vec<_> = (0..10).map(|_| line("1010", "0.10", "0")).collect();
        lines.push(line("4010", "0", "1.00"));
        let (_, total) = validate_and_convert(&lines).unwrap();
        assert_eq!(total, Decimal::from_str("1.00").unwrap());
    }

    #[test]
    fn three_lines_of_33_33_are_99_99_not_100() {
        let mut lines: Vec<_> = (0..3).map(|_| line("1010", "33.33", "0")).collect();
        lines.push(line("4010", "0", "100.00"));
        let err = validate_and_convert(&lines).unwrap_err();
        assert!(err.contains("out of balance") && err.contains("diff=0.01"), "{err}");
        lines.pop();
        lines.push(line("4010", "0", "99.99"));
        assert!(validate_and_convert(&lines).is_ok());
    }

    #[test]
    fn a_one_cent_imbalance_on_a_large_amount_is_caught() {
        // Above about 90 trillion f64 cannot represent every cent, so the old f64 sum could not see this cent.
        let bad = vec![line("1010", "9007199254740993.01", "0"), line("4010", "0", "9007199254740993.00")];
        assert!(validate_and_convert(&bad).unwrap_err().contains("out of balance"));
        let ok = vec![line("1010", "9007199254740993.01", "0"), line("4010", "0", "9007199254740993.01")];
        assert!(validate_and_convert(&ok).is_ok());
    }

    #[test]
    fn sub_cent_negative_two_sided_and_zero_lines_are_refused() {
        let sub = validate_and_convert(&[line("1010", "10.005", "0"), line("4010", "0", "10.005")]).unwrap_err();
        assert!(sub.contains("2 decimal places"), "{sub}");
        let neg = validate_and_convert(&[line("1010", "-5", "0"), line("4010", "0", "-5")]).unwrap_err();
        assert!(neg.contains("negative"), "{neg}");
        assert!(validate_and_convert(&[line("1010", "5", "5")]).unwrap_err().contains("both a debit and a credit"));
        assert!(validate_and_convert(&[line("1010", "0", "0")]).unwrap_err().contains("zero value"));
    }

    #[test]
    fn foreign_lines_are_converted_and_rounded_before_the_check() {
        let usd = JournalLineRequest { currency: "USD".into(), ..line("1030", "10.00", "0") }; // 1,300.00 KES
        assert!(validate_and_convert(&[usd, line("4010", "0", "1300.00")]).is_ok());
    }

    #[test]
    fn json_numbers_and_strings_parse_to_the_exact_decimal() {
        let l: JournalLineRequest = serde_json::from_str(
            r#"{"account_code":"1010","debit":1234.56,"credit":"0.10","description":null}"#,
        )
        .unwrap();
        assert_eq!(l.debit.to_string(), "1234.56");
        assert_eq!(l.credit.to_string(), "0.10");
        assert_eq!(l.currency, "KES");
    }
}
