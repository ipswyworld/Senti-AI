// core/api/src/countercheck/mod.rs
//
// Phase 11: the Countercheck Engine ("Senti Guardian"). docs/architecture/new_additions.md has the design.
//
// The FEE answers "is this figure right?"; Countercheck asks "does this make sense for this workspace?". It runs the
// checkers in checks.rs over the workspace's own books and keeps what they find in countercheck_findings (migration
// 128), the Issues Found queue, instead of interrupting anyone. A finding is deduplicated by fingerprint, refreshed on
// every run that still sees it, closed as resolved by the first run that no longer does, and never raised again
// once dismissed.
//
//   POST  /api/v2/countercheck/run                run the checkers now (manager)
//   GET   /api/v2/countercheck/findings           the queue, worst first (manager)
//   PATCH /api/v2/countercheck/findings/:id       acknowledge, resolve, dismiss or reopen (manager)
//   POST  /api/v2/countercheck/findings/:id/fix   apply the finding's one-click fix (accountant)
//   POST  /api/v2/countercheck/assess             conversational countercheck before a high-impact change
//                                                 (salary change, supplier payment) (accountant)
//
// Minimum roles are in middleware/workspace_roles.rs. The Audit Agent of Phase 11 part 4 is run_sweep_loop: every
// COUNTERCHECK_SWEEP_SECS (default 6 hours, 0 turns it off) it runs every checker for every active business and
// institutional workspace.

pub mod checks;
pub mod rules;

use axum::extract::{Path, Query, State};
use axum::Json;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::api::handlers::workspace_config::require_tenant;
use crate::auth::extractor::AuthUser;
use crate::error::AppError;
use crate::AppState;
use checks::{Candidate, CHECKERS, MAX_PER_RULE};
use rules::Severity;

fn db(e: sqlx::Error) -> AppError {
    if e.as_database_error().and_then(|d| d.code()).as_deref() == Some("23505") {
        return AppError::Conflict("The same issue is already open in the queue.".into());
    }
    AppError::Internal(e.to_string())
}

// ── engine ────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct CheckerOutcome {
    pub checker: String,
    pub ok: bool,
    pub found: usize,
    pub error: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct RunReport {
    pub tenant_id: String,
    pub checkers: Vec<CheckerOutcome>,
    /// Problems seen for the first time.
    pub new_findings: usize,
    /// Problems already in the queue and seen again.
    pub refreshed: usize,
    /// Problems the workspace dismissed earlier, not raised again.
    pub suppressed: usize,
    /// Open findings this run no longer saw, closed as resolved.
    pub auto_resolved: u64,
}

/// Run the named checkers (all of them when `only` is None) for one workspace and update its queue.
pub async fn run_for_tenant(
    pg: &PgPool,
    tenant_id: &str,
    only: Option<&[String]>,
    run_sentinel: bool,
) -> Result<RunReport, AppError> {
    let started: chrono::DateTime<chrono::Utc> =
        sqlx::query_scalar("SELECT NOW()").fetch_one(pg).await.map_err(db)?;

    let selected: Vec<&str> = match only {
        Some(names) => {
            for n in names {
                if !CHECKERS.contains(&n.as_str()) {
                    return Err(AppError::Validation(format!(
                        "Unknown checker '{n}'. Choose from: {}.",
                        CHECKERS.join(", ")
                    )));
                }
            }
            CHECKERS.iter().copied().filter(|c| names.iter().any(|n| n == c)).collect()
        }
        None => CHECKERS.to_vec(),
    };

    let mut report = RunReport {
        tenant_id: tenant_id.to_string(),
        checkers: Vec::new(),
        new_findings: 0,
        refreshed: 0,
        suppressed: 0,
        auto_resolved: 0,
    };

    for checker in selected {
        match checks::run_checker(checker, tenant_id, pg, run_sentinel).await {
            Ok(candidates) => {
                let mut per_rule: std::collections::HashMap<&str, i64> = Default::default();
                for c in &candidates {
                    *per_rule.entry(c.rule).or_default() += 1;
                    match persist(pg, tenant_id, c).await? {
                        Persisted::New => report.new_findings += 1,
                        Persisted::Refreshed => report.refreshed += 1,
                        Persisted::Suppressed => report.suppressed += 1,
                    }
                }
                // A rule that hit its per-run cap did not see everything, so its unseen findings are not proof that
                // the problem went away.
                let capped: Vec<String> =
                    per_rule.iter().filter(|(_, n)| **n >= MAX_PER_RULE).map(|(r, _)| r.to_string()).collect();
                report.auto_resolved += auto_resolve(pg, tenant_id, checker, started, &capped).await?;
                report.checkers.push(CheckerOutcome { checker: checker.into(), ok: true, found: candidates.len(), error: None });
            }
            Err(e) => {
                // One broken checker (a table missing on an old database, say) must not stop the others; its open
                // findings stay as they are because it did not get to look.
                tracing::warn!(tenant_id, checker, error = %e, "countercheck: checker failed");
                report.checkers.push(CheckerOutcome { checker: checker.into(), ok: false, found: 0, error: Some(e.to_string()) });
            }
        }
    }
    Ok(report)
}

enum Persisted {
    New,
    Refreshed,
    Suppressed,
}

async fn persist(pg: &PgPool, tenant_id: &str, c: &Candidate) -> Result<Persisted, AppError> {
    let fp = rules::fingerprint(c.checker, c.rule, &c.subject_ref);

    let dismissed: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM countercheck_findings WHERE tenant_id = $1 AND fingerprint = $2 AND status = 'dismissed')",
    )
    .bind(tenant_id)
    .bind(&fp)
    .fetch_one(pg)
    .await
    .map_err(db)?;
    if dismissed {
        return Ok(Persisted::Suppressed);
    }

    let inserted: bool = sqlx::query_scalar(
        r#"INSERT INTO countercheck_findings
               (tenant_id, checker, rule_name, subject_ref, fingerprint, severity, confidence, reason,
                recommended_fix, one_click_fix_available, fix_action, escalation_path, evidence)
           VALUES ($1, $2, $3, $4, $5, $6, $7::NUMERIC, $8, $9, $10, $11, $12, $13)
           ON CONFLICT (tenant_id, fingerprint) WHERE status IN ('open','acknowledged')
           DO UPDATE SET severity = EXCLUDED.severity,
                         confidence = EXCLUDED.confidence,
                         reason = EXCLUDED.reason,
                         recommended_fix = EXCLUDED.recommended_fix,
                         one_click_fix_available = EXCLUDED.one_click_fix_available,
                         fix_action = EXCLUDED.fix_action,
                         escalation_path = EXCLUDED.escalation_path,
                         evidence = EXCLUDED.evidence,
                         last_seen_at = NOW(),
                         seen_count = countercheck_findings.seen_count + 1
           RETURNING (xmax = 0)"#,
    )
    .bind(tenant_id)
    .bind(c.checker)
    .bind(c.rule)
    .bind(&c.subject_ref)
    .bind(&fp)
    .bind(c.severity.as_str())
    .bind((c.confidence.clamp(0.0, 1.0) * 1000.0).round() / 1000.0)
    .bind(&c.reason)
    .bind(&c.recommended_fix)
    .bind(c.fix_action.is_some())
    .bind(&c.fix_action)
    .bind(c.escalation_path)
    .bind(&c.evidence)
    .fetch_one(pg)
    .await
    .map_err(db)?;

    Ok(if inserted { Persisted::New } else { Persisted::Refreshed })
}

async fn auto_resolve(
    pg: &PgPool,
    tenant_id: &str,
    checker: &str,
    started: chrono::DateTime<chrono::Utc>,
    capped_rules: &[String],
) -> Result<u64, AppError> {
    let result = sqlx::query(
        r#"UPDATE countercheck_findings
              SET status = 'resolved', status_note = 'No longer detected.', status_changed_by = 'countercheck',
                  status_changed_at = NOW()
            WHERE tenant_id = $1 AND checker = $2 AND status IN ('open','acknowledged')
              AND last_seen_at < $3 AND NOT (rule_name = ANY($4))"#,
    )
    .bind(tenant_id)
    .bind(checker)
    .bind(started)
    .bind(capped_rules)
    .execute(pg)
    .await
    .map_err(db)?;
    Ok(result.rows_affected())
}

/// The Audit Agent: a background sweep over every active business and institutional workspace.
pub async fn run_sweep_loop(pg: PgPool) {
    let secs: u64 = std::env::var("COUNTERCHECK_SWEEP_SECS").ok().and_then(|v| v.parse().ok()).unwrap_or(6 * 60 * 60);
    if secs == 0 {
        tracing::info!("Countercheck sweep disabled (COUNTERCHECK_SWEEP_SECS=0)");
        return;
    }
    let run_sentinel = std::env::var("COUNTERCHECK_SWEEP_SENTINEL").map(|v| v == "1" || v == "true").unwrap_or(false);
    let mut interval = tokio::time::interval(std::time::Duration::from_secs(secs));
    interval.tick().await; // the first tick fires at once; let the gateway finish starting first
    loop {
        interval.tick().await;
        let tenants: Vec<String> = match sqlx::query_scalar(
            "SELECT tenant_id FROM tenants WHERE is_active AND tier IN ('business','institutional') ORDER BY tenant_id",
        )
        .fetch_all(&pg)
        .await
        {
            Ok(t) => t,
            Err(e) => {
                tracing::error!("Countercheck sweep: could not list workspaces: {e}");
                continue;
            }
        };
        let (mut new_total, mut resolved_total, mut failed) = (0usize, 0u64, 0usize);
        for tenant_id in &tenants {
            match run_for_tenant(&pg, tenant_id, None, run_sentinel).await {
                Ok(r) => {
                    new_total += r.new_findings;
                    resolved_total += r.auto_resolved;
                    failed += r.checkers.iter().filter(|c| !c.ok).count();
                }
                Err(e) => {
                    failed += 1;
                    tracing::warn!(tenant_id = %tenant_id, error = %e, "Countercheck sweep: workspace failed");
                }
            }
        }
        tracing::info!(
            "Countercheck sweep: {} workspace(s), {} new finding(s), {} resolved, {} checker failure(s)",
            tenants.len(),
            new_total,
            resolved_total,
            failed
        );
    }
}

// ── HTTP: run ─────────────────────────────────────────────────

#[derive(Debug, Default, Deserialize)]
pub struct RunRequest {
    #[serde(default)]
    pub checkers: Option<Vec<String>>,
}

pub async fn run_checks(
    State(state): State<AppState>,
    auth: AuthUser,
    body: Option<Json<RunRequest>>,
) -> Result<Json<RunReport>, AppError> {
    let tenant_id = require_tenant(&auth)?.to_string();
    let req = body.map(|Json(b)| b).unwrap_or_default();
    let report = run_for_tenant(&state.pg, &tenant_id, req.checkers.as_deref(), true).await?;
    Ok(Json(report))
}

// ── HTTP: the queue ───────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct Finding {
    pub finding_id: Uuid,
    pub checker: String,
    pub rule_name: String,
    pub subject_ref: String,
    pub severity: String,
    pub confidence: f64,
    pub reason: String,
    pub recommended_fix: String,
    pub one_click_fix_available: bool,
    pub escalation_path: String,
    pub evidence: serde_json::Value,
    pub status: String,
    pub status_note: Option<String>,
    pub status_changed_by: Option<String>,
    pub status_changed_at: Option<String>,
    pub first_seen_at: String,
    pub last_seen_at: String,
    pub seen_count: i32,
}

const FINDING_COLUMNS: &str = "finding_id, checker, rule_name, subject_ref, severity, confidence::FLOAT8 AS confidence, \
     reason, recommended_fix, one_click_fix_available, escalation_path, evidence, status, status_note, \
     status_changed_by, status_changed_at::TEXT AS status_changed_at, first_seen_at::TEXT AS first_seen_at, \
     last_seen_at::TEXT AS last_seen_at, seen_count";

fn finding_from_row(r: &sqlx::postgres::PgRow) -> Result<Finding, AppError> {
    let g = |e: sqlx::Error| AppError::Internal(e.to_string());
    Ok(Finding {
        finding_id: r.try_get("finding_id").map_err(g)?,
        checker: r.try_get("checker").map_err(g)?,
        rule_name: r.try_get("rule_name").map_err(g)?,
        subject_ref: r.try_get("subject_ref").map_err(g)?,
        severity: r.try_get("severity").map_err(g)?,
        confidence: r.try_get("confidence").map_err(g)?,
        reason: r.try_get("reason").map_err(g)?,
        recommended_fix: r.try_get("recommended_fix").map_err(g)?,
        one_click_fix_available: r.try_get("one_click_fix_available").map_err(g)?,
        escalation_path: r.try_get("escalation_path").map_err(g)?,
        evidence: r.try_get("evidence").map_err(g)?,
        status: r.try_get("status").map_err(g)?,
        status_note: r.try_get("status_note").map_err(g)?,
        status_changed_by: r.try_get("status_changed_by").map_err(g)?,
        status_changed_at: r.try_get("status_changed_at").map_err(g)?,
        first_seen_at: r.try_get("first_seen_at").map_err(g)?,
        last_seen_at: r.try_get("last_seen_at").map_err(g)?,
        seen_count: r.try_get("seen_count").map_err(g)?,
    })
}

#[derive(Debug, Deserialize)]
pub struct ListQuery {
    /// open (default) | acknowledged | active (open + acknowledged) | resolved | dismissed | all
    pub status: Option<String>,
    pub severity: Option<String>,
    pub checker: Option<String>,
    pub limit: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct FindingList {
    pub findings: Vec<Finding>,
    /// Active (open + acknowledged) findings by severity, for the widget's header.
    pub active_by_severity: serde_json::Value,
}

pub async fn list_findings(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(q): Query<ListQuery>,
) -> Result<Json<FindingList>, AppError> {
    let tenant_id = require_tenant(&auth)?.to_string();

    let statuses: Vec<String> = match q.status.as_deref().unwrap_or("active") {
        "active" => vec!["open".into(), "acknowledged".into()],
        "all" => vec!["open".into(), "acknowledged".into(), "resolved".into(), "dismissed".into()],
        s @ ("open" | "acknowledged" | "resolved" | "dismissed") => vec![s.into()],
        other => return Err(AppError::Validation(format!("Unknown status '{other}'"))),
    };
    if let Some(sev) = q.severity.as_deref() {
        if Severity::parse(sev).is_none() {
            return Err(AppError::Validation(format!("Unknown severity '{sev}'")));
        }
    }
    if let Some(ch) = q.checker.as_deref() {
        if !CHECKERS.contains(&ch) {
            return Err(AppError::Validation(format!("Unknown checker '{ch}'")));
        }
    }
    let limit = q.limit.unwrap_or(100).clamp(1, 500);

    let sql = format!(
        "SELECT {FINDING_COLUMNS} FROM countercheck_findings
          WHERE tenant_id = $1 AND status = ANY($2)
            AND ($3::TEXT IS NULL OR severity = $3) AND ($4::TEXT IS NULL OR checker = $4)
          ORDER BY CASE severity WHEN 'critical' THEN 0 WHEN 'high' THEN 1 WHEN 'medium' THEN 2 ELSE 3 END,
                   last_seen_at DESC
          LIMIT $5"
    );
    let rows = sqlx::query(&sql)
        .bind(&tenant_id)
        .bind(&statuses)
        .bind(q.severity.as_deref())
        .bind(q.checker.as_deref())
        .bind(limit)
        .fetch_all(&state.pg)
        .await
        .map_err(db)?;
    let findings = rows.iter().map(finding_from_row).collect::<Result<Vec<_>, _>>()?;

    let counts = sqlx::query(
        "SELECT severity, COUNT(*) AS n FROM countercheck_findings
          WHERE tenant_id = $1 AND status IN ('open','acknowledged') GROUP BY severity",
    )
    .bind(&tenant_id)
    .fetch_all(&state.pg)
    .await
    .map_err(db)?;
    let mut by_sev = json!({ "critical": 0, "high": 0, "medium": 0, "low": 0 });
    for r in &counts {
        let sev: String = r.try_get("severity").map_err(db)?;
        let n: i64 = r.try_get("n").map_err(db)?;
        by_sev[sev] = json!(n);
    }

    Ok(Json(FindingList { findings, active_by_severity: by_sev }))
}

#[derive(Debug, Deserialize)]
pub struct UpdateFinding {
    pub status: String,
    #[serde(default)]
    pub note: Option<String>,
}

pub async fn update_finding(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(finding_id): Path<Uuid>,
    Json(body): Json<UpdateFinding>,
) -> Result<Json<Finding>, AppError> {
    let tenant_id = require_tenant(&auth)?.to_string();
    let note = body.note.as_deref().map(str::trim).filter(|n| !n.is_empty()).map(|n| n.chars().take(2000).collect::<String>());
    if body.status == "dismissed" && note.is_none() {
        return Err(AppError::Validation("Say why the issue is being dismissed; it will not be raised again.".into()));
    }

    let current: Option<String> =
        sqlx::query_scalar("SELECT status FROM countercheck_findings WHERE finding_id = $1 AND tenant_id = $2")
            .bind(finding_id)
            .bind(&tenant_id)
            .fetch_optional(&state.pg)
            .await
            .map_err(db)?;
    let current = current.ok_or_else(|| AppError::NotFound("Finding not found".into()))?;
    if !rules::valid_status_transition(&current, &body.status) {
        return Err(AppError::Validation(format!("A finding that is {current} cannot be set to {}.", body.status)));
    }

    let sql = format!(
        "UPDATE countercheck_findings
            SET status = $3, status_note = $4, status_changed_by = $5, status_changed_at = NOW()
          WHERE finding_id = $1 AND tenant_id = $2 AND status = $6
          RETURNING {FINDING_COLUMNS}"
    );
    let row = sqlx::query(&sql)
        .bind(finding_id)
        .bind(&tenant_id)
        .bind(&body.status)
        .bind(&note)
        .bind(auth.user_hash())
        .bind(&current)
        .fetch_optional(&state.pg)
        .await
        .map_err(db)?
        .ok_or_else(|| AppError::Conflict("The finding changed while you were looking at it; reload and try again.".into()))?;
    Ok(Json(finding_from_row(&row)?))
}

// ── HTTP: one-click fixes ─────────────────────────────────────

pub async fn apply_fix(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(finding_id): Path<Uuid>,
) -> Result<Json<Finding>, AppError> {
    let tenant_id = require_tenant(&auth)?.to_string();
    let mut tx = state.pg.begin().await.map_err(db)?;

    let row = sqlx::query(
        "SELECT status, fix_action FROM countercheck_findings WHERE finding_id = $1 AND tenant_id = $2 FOR UPDATE",
    )
    .bind(finding_id)
    .bind(&tenant_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(db)?
    .ok_or_else(|| AppError::NotFound("Finding not found".into()))?;
    let status: String = row.try_get("status").map_err(db)?;
    let action: Option<serde_json::Value> = row.try_get("fix_action").map_err(db)?;
    if !matches!(status.as_str(), "open" | "acknowledged") {
        return Err(AppError::Conflict(format!("The finding is already {status}.")));
    }
    let action = action.ok_or_else(|| AppError::Validation("This finding has no one-click fix.".into()))?;
    let id_of = |key: &str| -> Result<Uuid, AppError> {
        action
            .get(key)
            .and_then(|v| v.as_str())
            .and_then(|s| Uuid::parse_str(s).ok())
            .ok_or_else(|| AppError::Internal(format!("Malformed fix action: missing {key}")))
    };

    let done = match action.get("type").and_then(|v| v.as_str()) {
        Some("cancel_supplier_invoice") => {
            let invoice_id = id_of("invoice_id")?;
            let n = sqlx::query(
                r#"UPDATE supplier_invoices
                      SET status = 'cancelled',
                          notes = CONCAT_WS(E'\n', NULLIF(notes, ''), 'Cancelled as a duplicate from the Countercheck queue.')
                    WHERE invoice_id = $1 AND tenant_id = $2 AND status IN ('pending','approved')
                      AND paid_amount = 0 AND gl_journal_id IS NULL"#,
            )
            .bind(invoice_id)
            .bind(&tenant_id)
            .execute(&mut *tx)
            .await
            .map_err(db)?
            .rows_affected();
            if n == 0 {
                return Err(AppError::Conflict(
                    "The invoice has been paid, posted or cancelled since this was found; resolve it by hand.".into(),
                ));
            }
            "Cancelled the duplicate supplier invoice."
        }
        Some("reject_expense_claim") => {
            let claim_id = id_of("claim_id")?;
            let n = sqlx::query(
                r#"UPDATE expense_claims
                      SET status = 'rejected', rejection_reason = 'Duplicate of an earlier claim (Countercheck).',
                          reviewed_at = NOW(), updated_at = NOW()
                    WHERE claim_id = $1 AND tenant_id = $2 AND status IN ('submitted','under_review')"#,
            )
            .bind(claim_id)
            .bind(&tenant_id)
            .execute(&mut *tx)
            .await
            .map_err(db)?
            .rows_affected();
            if n == 0 {
                return Err(AppError::Conflict(
                    "The claim has been decided since this was found; resolve it by hand.".into(),
                ));
            }
            "Rejected the duplicate expense claim."
        }
        other => return Err(AppError::Internal(format!("Unknown fix action {other:?}"))),
    };

    let sql = format!(
        "UPDATE countercheck_findings
            SET status = 'resolved', status_note = $3, status_changed_by = $4, status_changed_at = NOW()
          WHERE finding_id = $1 AND tenant_id = $2
          RETURNING {FINDING_COLUMNS}"
    );
    let updated = sqlx::query(&sql)
        .bind(finding_id)
        .bind(&tenant_id)
        .bind(done)
        .bind(auth.user_hash())
        .fetch_one(&mut *tx)
        .await
        .map_err(db)?;
    let finding = finding_from_row(&updated)?;
    tx.commit().await.map_err(db)?;
    Ok(Json(finding))
}

// ── HTTP: conversational countercheck ─────────────────────────

#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AssessRequest {
    /// "Increase John's salary to 500,000": the proposed new basic salary for one employee.
    SalaryChange { employee_id: Uuid, new_basic_salary: f64 },
    /// "Pay Acme 1.2M": a proposed payment to one supplier.
    SupplierPayment { supplier_id: Uuid, amount: f64 },
}

#[derive(Debug, Serialize)]
pub struct AssessResponse {
    #[serde(flatten)]
    pub assessment: rules::Assessment,
    /// What the proposal was compared with, so the confirmation can show it.
    pub compared_against: serde_json::Value,
}

pub async fn assess(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<AssessRequest>,
) -> Result<Json<AssessResponse>, AppError> {
    let tenant_id = require_tenant(&auth)?.to_string();
    let (assessment, compared_against) = match req {
        AssessRequest::SalaryChange { employee_id, new_basic_salary } => {
            let emp = sqlx::query(
                "SELECT basic_salary::FLOAT8 AS basic, job_title FROM employees WHERE employee_id = $1 AND tenant_id = $2",
            )
            .bind(employee_id)
            .bind(&tenant_id)
            .fetch_optional(&state.pg)
            .await
            .map_err(db)?
            .ok_or_else(|| AppError::NotFound("Employee not found".into()))?;
            let current: f64 = emp.try_get("basic").map_err(db)?;
            let job_title: Option<String> = emp.try_get("job_title").map_err(db)?;

            let mut peer_median = None;
            let mut peers = 0i64;
            if let Some(title) = job_title.as_deref().filter(|t| !t.trim().is_empty()) {
                let p = sqlx::query(
                    "SELECT (percentile_cont(0.5) WITHIN GROUP (ORDER BY basic_salary::FLOAT8))::FLOAT8 AS med, COUNT(*) AS n
                       FROM employees
                      WHERE tenant_id = $1 AND status = 'active' AND job_title = $2 AND employee_id <> $3 AND basic_salary > 0",
                )
                .bind(&tenant_id)
                .bind(title)
                .bind(employee_id)
                .fetch_one(&state.pg)
                .await
                .map_err(db)?;
                peers = p.try_get("n").map_err(db)?;
                let med: Option<f64> = p.try_get("med").map_err(db)?;
                // Fewer than three colleagues is not a "usual" level.
                if peers >= 3 {
                    peer_median = med;
                }
            }
            (
                rules::assess_salary_change(current, new_basic_salary, peer_median),
                json!({ "current_basic_salary": current, "job_title": job_title, "peer_count": peers,
                        "peer_median": peer_median }),
            )
        }
        AssessRequest::SupplierPayment { supplier_id, amount } => {
            let s = sqlx::query(
                r#"SELECT (percentile_cont(0.5) WITHIN GROUP (ORDER BY total_amount::FLOAT8)
                              FILTER (WHERE invoice_date >= CURRENT_DATE - 366))::FLOAT8 AS med,
                          (MAX(total_amount) FILTER (WHERE invoice_date >= CURRENT_DATE - 366))::FLOAT8 AS mx,
                          COUNT(*) FILTER (WHERE invoice_date >= CURRENT_DATE - 366) AS n,
                          COALESCE(SUM(balance_due) FILTER (WHERE status NOT IN ('paid','cancelled')), 0)::FLOAT8 AS outstanding
                     FROM supplier_invoices
                    WHERE tenant_id = $1 AND supplier_id = $2 AND status <> 'cancelled'"#,
            )
            .bind(&tenant_id)
            .bind(supplier_id)
            .fetch_one(&state.pg)
            .await
            .map_err(db)?;
            let med: Option<f64> = s.try_get("med").map_err(db)?;
            let mx: Option<f64> = s.try_get("mx").map_err(db)?;
            let n: i64 = s.try_get("n").map_err(db)?;
            let outstanding: f64 = s.try_get("outstanding").map_err(db)?;
            (
                rules::assess_supplier_payment(amount, med, mx, outstanding),
                json!({ "invoices_last_year": n, "median_invoice": med, "largest_invoice": mx, "outstanding": outstanding }),
            )
        }
    };
    Ok(Json(AssessResponse { assessment, compared_against }))
}
