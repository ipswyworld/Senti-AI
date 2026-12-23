// core/api/src/countercheck/checks.rs
//
// The checkers. Each reads one kind of problem out of the workspace's own records and returns candidate findings;
// the thresholds live in rules.rs. Following Phase 11's rule of wrapping what exists instead of rebuilding it:
//   financial     new and thin: unbalanced journals, supplier invoices and expense claims entered twice
//   fraud         Sentinel (sentinel.rs): runs its sweep, then queues its open high and critical detections
//   compliance    compliance cases that have stalled, active employees with no KRA PIN for PAYE
//   policy        money released without the approval the record itself required, self-approved claims
//   history       an expense account spending far above its usual month
//   document      large supplier bills with no source document attached
//   data_quality  invoice totals or VAT that do not add up, journals dated in the future, due before issue
//
// Every query is bounded (recent window plus LIMIT) and filtered by tenant_id, so a run stays cheap on a large
// workspace and never reads another tenant's rows, whichever pool it runs on.

use serde_json::json;
use sqlx::{PgPool, Row};
use uuid::Uuid;

use super::rules::{self, Severity};
use crate::error::AppError;

/// Most rows one rule may queue per run. A workspace with more than this has a systemic problem that the first page
/// of findings already shows.
pub(super) const MAX_PER_RULE: i64 = 100;

#[derive(Debug, Clone)]
pub struct Candidate {
    pub checker: &'static str,
    pub rule: &'static str,
    pub subject_ref: String,
    pub severity: Severity,
    pub confidence: f64,
    pub reason: String,
    pub recommended_fix: String,
    pub fix_action: Option<serde_json::Value>,
    pub escalation_path: &'static str,
    pub evidence: serde_json::Value,
}

pub const CHECKERS: &[&str] = &["financial", "fraud", "compliance", "policy", "history", "document", "data_quality"];

fn db(e: sqlx::Error) -> AppError {
    AppError::Internal(e.to_string())
}

fn get<'r, T>(row: &'r sqlx::postgres::PgRow, col: &str) -> Result<T, AppError>
where
    T: sqlx::Decode<'r, sqlx::Postgres> + sqlx::Type<sqlx::Postgres>,
{
    row.try_get::<T, _>(col).map_err(db)
}

/// Run one checker by name.
/// `run_sentinel`: whether the fraud checker first runs Sentinel's own sweep (which can open compliance cases). The
/// on-demand run does; the background sweep only does when COUNTERCHECK_SWEEP_SENTINEL=1.
pub async fn run_checker(name: &str, tenant_id: &str, pg: &PgPool, run_sentinel: bool) -> Result<Vec<Candidate>, AppError> {
    match name {
        "financial" => {
            let mut out = unbalanced_journals(tenant_id, pg).await?;
            out.extend(duplicate_supplier_invoices(tenant_id, pg).await?);
            out.extend(duplicate_expense_claims(tenant_id, pg).await?);
            Ok(out)
        }
        "fraud" => sentinel_detections(tenant_id, pg, run_sentinel).await,
        "compliance" => {
            let mut out = stalled_compliance_cases(tenant_id, pg).await?;
            out.extend(employees_without_kra_pin(tenant_id, pg).await?);
            Ok(out)
        }
        "policy" => {
            let mut out = released_without_approval(tenant_id, pg).await?;
            out.extend(self_approved_claims(tenant_id, pg).await?);
            Ok(out)
        }
        "history" => expense_spikes(tenant_id, pg).await,
        "document" => bills_without_documents(tenant_id, pg).await,
        "data_quality" => data_quality(tenant_id, pg).await,
        other => Err(AppError::Validation(format!("Unknown checker '{other}'"))),
    }
}

// ── financial ─────────────────────────────────────────────────

async fn unbalanced_journals(tenant_id: &str, pg: &PgPool) -> Result<Vec<Candidate>, AppError> {
    let rows = sqlx::query(
        r#"SELECT e.journal_id, e.entry_number, e.date::TEXT AS date,
                  COALESCE(SUM(l.debit), 0)::FLOAT8 AS dr, COALESCE(SUM(l.credit), 0)::FLOAT8 AS cr
             FROM gl_journal_entries e
             LEFT JOIN gl_journal_lines l ON l.journal_id = e.journal_id
            WHERE e.tenant_id = $1 AND e.status = 'posted' AND e.date >= CURRENT_DATE - 366
            GROUP BY e.journal_id, e.entry_number, e.date
           HAVING COALESCE(SUM(l.debit), 0) <> COALESCE(SUM(l.credit), 0)
            ORDER BY e.date DESC
            LIMIT $2"#,
    )
    .bind(tenant_id)
    .bind(MAX_PER_RULE)
    .fetch_all(pg)
    .await
    .map_err(db)?;

    let mut out = Vec::with_capacity(rows.len());
    for r in &rows {
        let id: Uuid = get(r, "journal_id")?;
        let number: String = get(r, "entry_number")?;
        let date: String = get(r, "date")?;
        let dr: f64 = get(r, "dr")?;
        let cr: f64 = get(r, "cr")?;
        out.push(Candidate {
            checker: "financial",
            rule: "unbalanced_journal",
            subject_ref: format!("journal:{id}"),
            severity: Severity::Critical,
            confidence: 0.99,
            reason: format!(
                "Journal {number} ({date}) does not balance: debits KES {} against credits KES {}.",
                rules::kes(dr),
                rules::kes(cr)
            ),
            recommended_fix: "Reverse the journal and post it again with equal debits and credits.".into(),
            fix_action: None,
            escalation_path: "accountant",
            evidence: json!({ "journal_id": id, "entry_number": number, "date": date, "debits": dr, "credits": cr,
                              "difference": dr - cr }),
        });
    }
    Ok(out)
}

async fn duplicate_supplier_invoices(tenant_id: &str, pg: &PgPool) -> Result<Vec<Candidate>, AppError> {
    let rows = sqlx::query(
        r#"SELECT a.invoice_id AS first_id, b.invoice_id AS second_id,
                  a.invoice_number AS first_number, b.invoice_number AS second_number,
                  a.invoice_date::TEXT AS first_date, b.invoice_date::TEXT AS second_date,
                  (b.invoice_date - a.invoice_date) AS days_apart,
                  a.total_amount::FLOAT8 AS amount, b.status AS second_status, b.paid_amount::FLOAT8 AS second_paid,
                  (b.gl_journal_id IS NULL) AS second_unposted,
                  s.name AS supplier_name
             FROM supplier_invoices a
             JOIN supplier_invoices b
               ON b.tenant_id = a.tenant_id AND b.supplier_id = a.supplier_id AND b.invoice_id <> a.invoice_id
              AND b.total_amount = a.total_amount
              AND (b.invoice_date > a.invoice_date OR (b.invoice_date = a.invoice_date AND b.created_at > a.created_at))
              AND b.invoice_date - a.invoice_date <= 7
             LEFT JOIN suppliers s ON s.supplier_id = a.supplier_id
            WHERE a.tenant_id = $1 AND a.status <> 'cancelled' AND b.status <> 'cancelled'
              AND a.total_amount > 0 AND a.invoice_date >= CURRENT_DATE - 180
            ORDER BY b.invoice_date DESC
            LIMIT $2"#,
    )
    .bind(tenant_id)
    .bind(MAX_PER_RULE)
    .fetch_all(pg)
    .await
    .map_err(db)?;

    let mut out = Vec::with_capacity(rows.len());
    for r in &rows {
        let first: Uuid = get(r, "first_id")?;
        let second: Uuid = get(r, "second_id")?;
        let first_no: String = get(r, "first_number")?;
        let second_no: String = get(r, "second_number")?;
        let days: i32 = get(r, "days_apart")?;
        let amount: f64 = get(r, "amount")?;
        let second_status: String = get(r, "second_status")?;
        let second_paid: f64 = get(r, "second_paid")?;
        let second_unposted: bool = get(r, "second_unposted")?;
        let supplier: Option<String> = get(r, "supplier_name")?;
        let supplier = supplier.unwrap_or_else(|| "the same supplier".into());
        let same_number = first_no.trim().eq_ignore_ascii_case(second_no.trim());
        let (severity, confidence) = rules::duplicate_invoice_confidence(same_number, days as i64);
        // Cancelling the later copy is safe only while nothing has been paid on it and it is not yet in the ledger
        // (a posted bill needs a reversing journal, which is the accountant's call).
        let cancellable = second_paid == 0.0 && second_unposted && matches!(second_status.as_str(), "pending" | "approved");
        out.push(Candidate {
            checker: "financial",
            rule: "duplicate_supplier_invoice",
            subject_ref: format!("supplier_invoice:{second}"),
            severity,
            confidence,
            reason: if same_number {
                format!("Invoice {second_no} from {supplier} (KES {}) was entered twice.", rules::kes(amount))
            } else {
                format!(
                    "Invoices {first_no} and {second_no} from {supplier} are both KES {}, {days} day(s) apart.",
                    rules::kes(amount)
                )
            },
            recommended_fix: if cancellable {
                format!("If it is the same bill, cancel invoice {second_no} so it is not paid twice.")
            } else {
                format!("Check with {supplier} whether {second_no} is a second bill; if not, credit it back.")
            },
            fix_action: cancellable.then(|| json!({ "type": "cancel_supplier_invoice", "invoice_id": second })),
            escalation_path: "accountant",
            evidence: json!({ "first_invoice_id": first, "second_invoice_id": second, "first_number": first_no,
                              "second_number": second_no, "amount": amount, "days_apart": days,
                              "first_date": get::<String>(r, "first_date")?, "second_date": get::<String>(r, "second_date")? }),
        });
    }
    Ok(out)
}

async fn duplicate_expense_claims(tenant_id: &str, pg: &PgPool) -> Result<Vec<Candidate>, AppError> {
    let rows = sqlx::query(
        r#"SELECT a.claim_id AS first_id, b.claim_id AS second_id,
                  a.claim_number AS first_number, b.claim_number AS second_number,
                  a.title AS first_title, b.title AS second_title,
                  a.total_amount::FLOAT8 AS amount, b.status AS second_status
             FROM expense_claims a
             JOIN expense_claims b
               ON b.tenant_id = a.tenant_id AND b.employee_id = a.employee_id AND b.claim_id <> a.claim_id
              AND b.total_amount = a.total_amount AND b.created_at > a.created_at
              AND b.created_at - a.created_at <= INTERVAL '3 days'
            WHERE a.tenant_id = $1
              AND a.status NOT IN ('draft','rejected','cancelled') AND b.status NOT IN ('draft','rejected','cancelled')
              AND a.total_amount > 0 AND a.created_at >= NOW() - INTERVAL '90 days'
            ORDER BY b.created_at DESC
            LIMIT $2"#,
    )
    .bind(tenant_id)
    .bind(MAX_PER_RULE)
    .fetch_all(pg)
    .await
    .map_err(db)?;

    let mut out = Vec::with_capacity(rows.len());
    for r in &rows {
        let first: Uuid = get(r, "first_id")?;
        let second: Uuid = get(r, "second_id")?;
        let first_no: String = get(r, "first_number")?;
        let second_no: String = get(r, "second_number")?;
        let first_title: String = get(r, "first_title")?;
        let second_title: String = get(r, "second_title")?;
        let amount: f64 = get(r, "amount")?;
        let second_status: String = get(r, "second_status")?;
        let same_title = first_title.trim().eq_ignore_ascii_case(second_title.trim());
        let (severity, confidence) = rules::duplicate_claim_confidence(same_title);
        let rejectable = matches!(second_status.as_str(), "submitted" | "under_review");
        out.push(Candidate {
            checker: "financial",
            rule: "duplicate_expense_claim",
            subject_ref: format!("expense_claim:{second}"),
            severity,
            confidence,
            reason: format!(
                "Expense claims {first_no} and {second_no} are by the same person for KES {}, within three days.",
                rules::kes(amount)
            ),
            recommended_fix: if rejectable {
                format!("If it is the same expense, reject claim {second_no}.")
            } else {
                format!("Confirm with the claimant that {second_no} is a separate expense.")
            },
            fix_action: rejectable.then(|| json!({ "type": "reject_expense_claim", "claim_id": second })),
            escalation_path: "manager",
            evidence: json!({ "first_claim_id": first, "second_claim_id": second, "first_number": first_no,
                              "second_number": second_no, "amount": amount, "same_title": same_title }),
        });
    }
    Ok(out)
}

// ── fraud: Sentinel ───────────────────────────────────────────

async fn sentinel_detections(tenant_id: &str, pg: &PgPool, run_sentinel: bool) -> Result<Vec<Candidate>, AppError> {
    // Run Sentinel's own rules first so the queue reflects today's transactions, not only the last manual sweep.
    // Best effort: a Sentinel failure must not hide what it already found.
    if run_sentinel {
        if let Err(e) = crate::sentinel::run_detections_for_tenant(tenant_id, pg).await {
            tracing::warn!(tenant_id, error = %e, "countercheck: Sentinel sweep failed; queueing stored detections only");
        }
    }

    let rows = sqlx::query(
        r#"SELECT d.detection_id, d.rule_name, d.subject_ref, d.severity, d.case_id, d.details,
                  d.detected_at::TEXT AS detected_at, c.status AS case_status
             FROM sentinel_detections d
             LEFT JOIN compliance_cases c ON c.case_id = d.case_id
            WHERE d.tenant_id = $1 AND d.detected_at > NOW() - INTERVAL '7 days'
              AND d.severity IN ('high','critical')
              AND (c.case_id IS NULL OR c.status <> 'closed')
            ORDER BY d.detected_at DESC
            LIMIT $2"#,
    )
    .bind(tenant_id)
    .bind(MAX_PER_RULE)
    .fetch_all(pg)
    .await
    .map_err(db)?;

    let mut out = Vec::with_capacity(rows.len());
    for r in &rows {
        let id: Uuid = get(r, "detection_id")?;
        let rule_name: String = get(r, "rule_name")?;
        let subject: String = get(r, "subject_ref")?;
        let severity: String = get(r, "severity")?;
        let case_id: Option<Uuid> = get(r, "case_id")?;
        let details: serde_json::Value = get(r, "details")?;
        let risk = details.get("risk_score").and_then(|v| v.as_f64()).unwrap_or(0.5);
        out.push(Candidate {
            checker: "fraud",
            rule: "sentinel_detection",
            subject_ref: format!("sentinel_detection:{id}"),
            severity: Severity::parse(&severity).unwrap_or(Severity::High),
            confidence: risk.clamp(0.3, 0.99),
            reason: format!("Sentinel flagged {} for {}.", subject, rule_name.replace('_', " ")),
            recommended_fix: match case_id {
                Some(_) => "Review the linked compliance case and record what you found.".into(),
                None => "Open a compliance case and review the transactions behind this flag.".into(),
            },
            fix_action: None,
            escalation_path: "compliance",
            evidence: json!({ "detection_id": id, "rule_name": rule_name, "subject_ref": subject, "case_id": case_id,
                              "case_status": get::<Option<String>>(r, "case_status")?,
                              "detected_at": get::<String>(r, "detected_at")?, "details": details }),
        });
    }
    Ok(out)
}

// ── compliance ────────────────────────────────────────────────

async fn stalled_compliance_cases(tenant_id: &str, pg: &PgPool) -> Result<Vec<Candidate>, AppError> {
    let rows = sqlx::query(
        r#"SELECT case_id, subject_ref, case_type, status, assigned_investigator,
                  EXTRACT(DAY FROM NOW() - opened_at)::INT AS age_days
             FROM compliance_cases
            WHERE tenant_id = $1 AND status IN ('open','investigating','escalated')
              AND opened_at < NOW() - INTERVAL '14 days'
            ORDER BY opened_at
            LIMIT $2"#,
    )
    .bind(tenant_id)
    .bind(MAX_PER_RULE)
    .fetch_all(pg)
    .await
    .map_err(db)?;

    let mut out = Vec::with_capacity(rows.len());
    for r in &rows {
        let id: Uuid = get(r, "case_id")?;
        let subject: String = get(r, "subject_ref")?;
        let case_type: String = get(r, "case_type")?;
        let status: String = get(r, "status")?;
        let assignee: Option<String> = get(r, "assigned_investigator")?;
        let age: i32 = get(r, "age_days")?;
        let severity = if status == "escalated" || age > 30 { Severity::High } else { Severity::Medium };
        out.push(Candidate {
            checker: "compliance",
            rule: "stalled_case",
            subject_ref: format!("compliance_case:{id}"),
            severity,
            confidence: 0.9,
            reason: format!(
                "The {} case on {subject} has been {status} for {age} days{}.",
                case_type.replace('_', " "),
                if assignee.is_none() { " with no investigator assigned" } else { "" }
            ),
            recommended_fix: if assignee.is_none() {
                "Assign an investigator, or close the case with a resolution.".into()
            } else {
                "Ask the investigator for an update, or close the case with a resolution.".into()
            },
            fix_action: None,
            escalation_path: "compliance",
            evidence: json!({ "case_id": id, "subject_ref": subject, "case_type": case_type, "status": status,
                              "assigned_investigator": assignee, "age_days": age }),
        });
    }
    Ok(out)
}

async fn employees_without_kra_pin(tenant_id: &str, pg: &PgPool) -> Result<Vec<Candidate>, AppError> {
    let rows = sqlx::query(
        r#"SELECT employee_id, employee_number, first_name, last_name
             FROM employees
            WHERE tenant_id = $1 AND status = 'active' AND COALESCE(TRIM(kra_pin), '') = ''
            ORDER BY employee_number
            LIMIT $2"#,
    )
    .bind(tenant_id)
    .bind(MAX_PER_RULE)
    .fetch_all(pg)
    .await
    .map_err(db)?;

    let mut out = Vec::with_capacity(rows.len());
    for r in &rows {
        let id: Uuid = get(r, "employee_id")?;
        let number: String = get(r, "employee_number")?;
        let name = format!("{} {}", get::<String>(r, "first_name")?, get::<String>(r, "last_name")?);
        out.push(Candidate {
            checker: "compliance",
            rule: "employee_missing_kra_pin",
            subject_ref: format!("employee:{id}"),
            severity: Severity::Medium,
            confidence: 0.95,
            reason: format!("{name} ({number}) is on the payroll with no KRA PIN; the PAYE return needs one."),
            recommended_fix: "Add the employee's KRA PIN before the next payroll run.".into(),
            fix_action: None,
            escalation_path: "accountant",
            evidence: json!({ "employee_id": id, "employee_number": number }),
        });
    }
    Ok(out)
}

// ── policy ────────────────────────────────────────────────────

async fn released_without_approval(tenant_id: &str, pg: &PgPool) -> Result<Vec<Candidate>, AppError> {
    let mut out = Vec::new();

    let invoices = sqlx::query(
        r#"SELECT invoice_id, invoice_number, status, paid_amount::FLOAT8 AS paid, total_amount::FLOAT8 AS total
             FROM supplier_invoices
            WHERE tenant_id = $1 AND requires_approval AND approved_by IS NULL
              AND (status IN ('paid','partially_paid') OR paid_amount > 0)
              AND invoice_date >= CURRENT_DATE - 366
            ORDER BY invoice_date DESC
            LIMIT $2"#,
    )
    .bind(tenant_id)
    .bind(MAX_PER_RULE)
    .fetch_all(pg)
    .await
    .map_err(db)?;
    for r in &invoices {
        let id: Uuid = get(r, "invoice_id")?;
        let number: String = get(r, "invoice_number")?;
        let paid: f64 = get(r, "paid")?;
        out.push(Candidate {
            checker: "policy",
            rule: "paid_without_approval",
            subject_ref: format!("supplier_invoice:{id}"),
            severity: Severity::High,
            confidence: 0.95,
            reason: format!(
                "Supplier invoice {number} needed approval but KES {} was paid with no approval recorded.",
                rules::kes(paid)
            ),
            recommended_fix: "Have a manager review and approve the invoice after the fact, and find out how the \
                              payment went out without it."
                .into(),
            fix_action: None,
            escalation_path: "owner",
            evidence: json!({ "invoice_id": id, "invoice_number": number, "paid": paid,
                              "total": get::<f64>(r, "total")?, "status": get::<String>(r, "status")? }),
        });
    }

    let claims = sqlx::query(
        r#"SELECT claim_id, claim_number, total_amount::FLOAT8 AS amount
             FROM expense_claims
            WHERE tenant_id = $1 AND status = 'paid' AND approved_by IS NULL
              AND created_at >= NOW() - INTERVAL '366 days'
            ORDER BY created_at DESC
            LIMIT $2"#,
    )
    .bind(tenant_id)
    .bind(MAX_PER_RULE)
    .fetch_all(pg)
    .await
    .map_err(db)?;
    for r in &claims {
        let id: Uuid = get(r, "claim_id")?;
        let number: String = get(r, "claim_number")?;
        let amount: f64 = get(r, "amount")?;
        out.push(Candidate {
            checker: "policy",
            rule: "paid_without_approval",
            subject_ref: format!("expense_claim:{id}"),
            severity: Severity::High,
            confidence: 0.95,
            reason: format!("Expense claim {number} (KES {}) was paid with no approval recorded.", rules::kes(amount)),
            recommended_fix: "Have a manager review the claim, and find out how it was paid without approval.".into(),
            fix_action: None,
            escalation_path: "owner",
            evidence: json!({ "claim_id": id, "claim_number": number, "amount": amount }),
        });
    }
    Ok(out)
}

async fn self_approved_claims(tenant_id: &str, pg: &PgPool) -> Result<Vec<Candidate>, AppError> {
    let rows = sqlx::query(
        r#"SELECT claim_id, claim_number, total_amount::FLOAT8 AS amount
             FROM expense_claims
            WHERE tenant_id = $1 AND approved_by IS NOT NULL AND approved_by = employee_id
              AND created_at >= NOW() - INTERVAL '366 days'
            ORDER BY created_at DESC
            LIMIT $2"#,
    )
    .bind(tenant_id)
    .bind(MAX_PER_RULE)
    .fetch_all(pg)
    .await
    .map_err(db)?;

    let mut out = Vec::with_capacity(rows.len());
    for r in &rows {
        let id: Uuid = get(r, "claim_id")?;
        let number: String = get(r, "claim_number")?;
        let amount: f64 = get(r, "amount")?;
        out.push(Candidate {
            checker: "policy",
            rule: "self_approved_claim",
            subject_ref: format!("expense_claim:{id}"),
            severity: Severity::High,
            confidence: 0.99,
            reason: format!("Expense claim {number} (KES {}) was approved by the person who made it.", rules::kes(amount)),
            recommended_fix: "Have a different manager review the claim.".into(),
            fix_action: None,
            escalation_path: "owner",
            evidence: json!({ "claim_id": id, "claim_number": number, "amount": amount }),
        });
    }
    Ok(out)
}

// ── historical pattern ────────────────────────────────────────

async fn expense_spikes(tenant_id: &str, pg: &PgPool) -> Result<Vec<Candidate>, AppError> {
    let rows = sqlx::query(
        r#"SELECT a.code, a.name, e.period, SUM(l.debit - l.credit)::FLOAT8 AS net,
                  to_char(CURRENT_DATE, 'YYYY-MM') AS current_period
             FROM gl_journal_lines l
             JOIN gl_journal_entries e ON e.journal_id = l.journal_id
             JOIN gl_accounts a ON a.account_id = l.account_id
            WHERE e.tenant_id = $1 AND e.status = 'posted' AND a.account_type = 'expense'
              AND e.date >= (date_trunc('month', CURRENT_DATE) - INTERVAL '6 months')::DATE
            GROUP BY a.code, a.name, e.period
            ORDER BY a.code, e.period"#,
    )
    .bind(tenant_id)
    .fetch_all(pg)
    .await
    .map_err(db)?;

    // code -> (name, current month, earlier months)
    let mut by_account: std::collections::BTreeMap<String, (String, f64, Vec<f64>)> = Default::default();
    for r in &rows {
        let code: String = get(r, "code")?;
        let name: String = get(r, "name")?;
        let period: String = get(r, "period")?;
        let net: f64 = get(r, "net")?;
        let current: String = get(r, "current_period")?;
        let entry = by_account.entry(code).or_insert_with(|| (name, 0.0, Vec::new()));
        if period == current {
            entry.1 += net;
        } else if period < current {
            entry.2.push(net);
        }
    }

    let mut out = Vec::new();
    for (code, (name, current, history)) in by_account {
        if let Some(spike) = rules::spending_spike(current, &history) {
            let (severity, confidence) = rules::spike_severity(spike.ratio);
            out.push(Candidate {
                checker: "history",
                rule: "expense_spike",
                subject_ref: format!("gl_account:{code}"),
                severity,
                confidence,
                reason: format!(
                    "{name} ({code}) is at KES {} this month, {:.1} times its usual KES {} a month.",
                    rules::kes(spike.current),
                    spike.ratio,
                    rules::kes(spike.baseline)
                ),
                recommended_fix: "Look at this month's postings to the account for a mis-posting or an expense that \
                                  needs explaining."
                    .into(),
                fix_action: None,
                escalation_path: "manager",
                evidence: json!({ "account_code": code, "account_name": name, "current": spike.current,
                                  "baseline": spike.baseline, "ratio": spike.ratio,
                                  "months_of_history": spike.months_of_history }),
            });
        }
    }
    Ok(out)
}

// ── document ──────────────────────────────────────────────────

/// Bills at or above this need the supplier's document on file.
const DOCUMENT_REQUIRED_KES: f64 = 100_000.0;

async fn bills_without_documents(tenant_id: &str, pg: &PgPool) -> Result<Vec<Candidate>, AppError> {
    let rows = sqlx::query(
        r#"SELECT invoice_id, invoice_number, total_amount::FLOAT8 AS amount
             FROM supplier_invoices
            WHERE tenant_id = $1 AND ocr_id IS NULL AND total_amount::FLOAT8 >= $2
              AND status IN ('approved','partially_paid','paid')
              AND invoice_date >= CURRENT_DATE - 366
            ORDER BY total_amount DESC
            LIMIT $3"#,
    )
    .bind(tenant_id)
    .bind(DOCUMENT_REQUIRED_KES)
    .bind(MAX_PER_RULE)
    .fetch_all(pg)
    .await
    .map_err(db)?;

    let mut out = Vec::with_capacity(rows.len());
    for r in &rows {
        let id: Uuid = get(r, "invoice_id")?;
        let number: String = get(r, "invoice_number")?;
        let amount: f64 = get(r, "amount")?;
        out.push(Candidate {
            checker: "document",
            rule: "bill_without_document",
            subject_ref: format!("supplier_invoice:{id}"),
            severity: Severity::Low,
            confidence: 0.9,
            reason: format!(
                "Supplier invoice {number} (KES {}) was approved with no copy of the supplier's invoice attached.",
                rules::kes(amount)
            ),
            recommended_fix: "Upload the supplier's invoice; KRA needs it to support the input VAT claimed.".into(),
            fix_action: None,
            escalation_path: "accountant",
            evidence: json!({ "invoice_id": id, "invoice_number": number, "amount": amount }),
        });
    }
    Ok(out)
}

// ── data quality ──────────────────────────────────────────────

async fn data_quality(tenant_id: &str, pg: &PgPool) -> Result<Vec<Candidate>, AppError> {
    let mut out = Vec::new();

    let invoices = sqlx::query(
        r#"SELECT invoice_id, invoice_number, subtotal::FLOAT8 AS subtotal, vat_amount::FLOAT8 AS vat,
                  total_amount::FLOAT8 AS total, (due_date IS NOT NULL AND due_date < invoice_date) AS due_before_issue
             FROM supplier_invoices
            WHERE tenant_id = $1 AND status <> 'cancelled' AND invoice_date >= CURRENT_DATE - 366
            ORDER BY invoice_date DESC
            LIMIT 1000"#,
    )
    .bind(tenant_id)
    .fetch_all(pg)
    .await
    .map_err(db)?;
    for r in &invoices {
        if out.len() as i64 >= MAX_PER_RULE {
            break;
        }
        let id: Uuid = get(r, "invoice_id")?;
        let number: String = get(r, "invoice_number")?;
        let subtotal: f64 = get(r, "subtotal")?;
        let vat: f64 = get(r, "vat")?;
        let total: f64 = get(r, "total")?;
        let due_before_issue: bool = get(r, "due_before_issue")?;
        let evidence = json!({ "invoice_id": id, "invoice_number": number, "subtotal": subtotal, "vat": vat, "total": total });
        if subtotal > 0.0 && !rules::totals_add_up(subtotal, vat, total) {
            out.push(Candidate {
                checker: "data_quality",
                rule: "invoice_total_mismatch",
                subject_ref: format!("supplier_invoice:{id}"),
                severity: Severity::Medium,
                confidence: 0.7,
                reason: format!(
                    "Supplier invoice {number}: subtotal KES {} plus VAT KES {} does not equal the total KES {}.",
                    rules::kes(subtotal),
                    rules::kes(vat),
                    rules::kes(total)
                ),
                recommended_fix: "Correct the amounts from the supplier's document.".into(),
                fix_action: None,
                escalation_path: "accountant",
                evidence: evidence.clone(),
            });
        }
        if !rules::vat_matches_a_rate(subtotal, vat) {
            out.push(Candidate {
                checker: "data_quality",
                rule: "invoice_vat_rate",
                subject_ref: format!("supplier_invoice:{id}"),
                severity: Severity::Low,
                confidence: 0.55,
                reason: format!(
                    "Supplier invoice {number}: VAT of KES {} is not 16%, 8% or 0% of the KES {} subtotal.",
                    rules::kes(vat),
                    rules::kes(subtotal)
                ),
                recommended_fix: "Check the VAT against the supplier's document; claiming the wrong input VAT is \
                                  corrected by KRA with penalties."
                    .into(),
                fix_action: None,
                escalation_path: "accountant",
                evidence: evidence.clone(),
            });
        }
        if due_before_issue {
            out.push(Candidate {
                checker: "data_quality",
                rule: "due_before_issue",
                subject_ref: format!("supplier_invoice:{id}"),
                severity: Severity::Low,
                confidence: 0.9,
                reason: format!("Supplier invoice {number} is due before the date it was issued."),
                recommended_fix: "Correct the invoice or due date.".into(),
                fix_action: None,
                escalation_path: "accountant",
                evidence,
            });
        }
    }

    let future = sqlx::query(
        r#"SELECT journal_id, entry_number, date::TEXT AS date
             FROM gl_journal_entries
            WHERE tenant_id = $1 AND status = 'posted' AND date > CURRENT_DATE + 1
            ORDER BY date DESC
            LIMIT $2"#,
    )
    .bind(tenant_id)
    .bind(MAX_PER_RULE)
    .fetch_all(pg)
    .await
    .map_err(db)?;
    for r in &future {
        let id: Uuid = get(r, "journal_id")?;
        let number: String = get(r, "entry_number")?;
        let date: String = get(r, "date")?;
        out.push(Candidate {
            checker: "data_quality",
            rule: "future_dated_journal",
            subject_ref: format!("journal:{id}"),
            severity: Severity::Medium,
            confidence: 0.85,
            reason: format!("Journal {number} is posted with a future date ({date}), so it already counts in reports."),
            recommended_fix: "Reverse it and post it on the right date, or keep it as a draft until then.".into(),
            fix_action: None,
            escalation_path: "accountant",
            evidence: json!({ "journal_id": id, "entry_number": number, "date": date }),
        });
    }
    Ok(out)
}
