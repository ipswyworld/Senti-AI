// core/api/src/api/handlers/loan_origination.rs
//
// Task #246: Loan Origination System, net-new (confirmed nothing
// institutional-native existed before this - see migration file's
// header). Real underwriting math (standard reducing-balance EMI
// formula, the same one this session's Personal Calculators page
// already uses for the same computation - not reinvented here), a
// disclosed rule-based risk score (not a fabricated ML claim), and a
// real alternative-data hook: if the borrower is also a Senti tenant,
// their own posted ledger (gl_journal_entries against Sales Revenue)
// feeds the score instead of trusting a self-declared income figure
// alone - exactly the "your own ledger data becomes your credit file"
// idea from this project's design conversation.

use axum::{Json, extract::{State, Path, Query}};
use serde::{Deserialize, Serialize};
use sqlx::Row;
use crate::{AppState, error::AppError};
use crate::auth::extractor::AuthUser;
use super::workspace_config::{require_tenant, require_institutional_tier};

/// Standard reducing-balance EMI formula: M = P * r(1+r)^n / ((1+r)^n - 1)
/// where r is the monthly rate. Same math this session's Personal
/// Calculators page uses - not reinvented, just applied here to loan
/// underwriting instead of a user-facing calculator.
fn monthly_payment(principal: f64, annual_rate_pct: f64, term_months: i32) -> f64 {
    if term_months <= 0 { return principal; }
    let r = (annual_rate_pct / 100.0) / 12.0;
    if r == 0.0 { return principal / term_months as f64; }
    let factor = (1.0 + r).powi(term_months);
    principal * r * factor / (factor - 1.0)
}

struct ScoreResult {
    monthly_payment: f64,
    dti_ratio:       f64,
    risk_score:       f64,
}

/// Real, disclosed rule-based v1 scorer (not a fabricated ML claim -
/// documented as such deliberately). Base 50, adjusted by DTI band and,
/// when the borrower is a real Senti tenant, by their actual trailing
/// 3-month posted revenue (gl_journal_entries credited to Sales
/// Revenue, account code 4010 - the same account every business
/// template seeds via #239's apply_template).
async fn score_application(
    pool:                    &sqlx::PgPool,
    requested_amount:        f64,
    annual_rate_pct:          f64,
    term_months:              i32,
    declared_monthly_income:   Option<f64>,
    borrower_tenant_id:        Option<&str>,
) -> ScoreResult {
    let payment = monthly_payment(requested_amount, annual_rate_pct, term_months);

    let income = declared_monthly_income.filter(|i| *i > 0.0);
    let dti = income.map(|i| payment / i).unwrap_or(1.0); // no declared income = treat as maximally risky

    let mut score: f64 = 50.0;
    if dti < 0.30 { score += 20.0; }
    else if dti < 0.50 { score += 10.0; }
    else if dti > 0.60 { score -= 20.0; }

    if let Some(tenant_id) = borrower_tenant_id {
        let row = sqlx::query(
            "SELECT COALESCE(AVG(monthly_total), 0)::float8 AS avg_monthly_revenue FROM ( \
                SELECT to_char(j.date, 'YYYY-MM') AS ym, SUM(l.credit)::float8 AS monthly_total \
                FROM gl_journal_lines l \
                JOIN gl_journal_entries j ON j.journal_id = l.journal_id \
                JOIN gl_accounts a ON a.account_id = l.account_id \
                WHERE j.tenant_id = $1 AND a.code = '4010' AND j.date >= CURRENT_DATE - INTERVAL '3 months' \
                GROUP BY ym \
             ) monthly"
        )
        .bind(tenant_id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten();

        if let Some(row) = row {
            let avg_revenue: f64 = row.try_get("avg_monthly_revenue").unwrap_or(0.0);
            if avg_revenue > 0.0 {
                // Real posted revenue history is a stronger signal than
                // a self-declared number - reward it.
                score += 15.0;
                if requested_amount > avg_revenue * 5.0 {
                    // Over-leveraged relative to the borrower's own
                    // demonstrated revenue.
                    score -= 10.0;
                }
            }
        }
    }

    ScoreResult {
        monthly_payment: payment,
        dti_ratio: dti,
        risk_score: score.clamp(0.0, 100.0),
    }
}

#[derive(Debug, Serialize)]
pub struct LoanApplicationSummary {
    pub application_id:      String,
    pub borrower_name:       String,
    pub requested_amount:     f64,
    pub approved_amount:       Option<f64>,
    pub term_months:            i32,
    pub interest_rate_pct:       f64,
    pub monthly_payment:          Option<f64>,
    pub dti_ratio:                  Option<f64>,
    pub risk_score:                  Option<f64>,
    pub status:                       String,
    pub decision_reason:              Option<String>,
}

fn row_to_summary(row: &sqlx::postgres::PgRow) -> LoanApplicationSummary {
    LoanApplicationSummary {
        application_id: row.try_get::<uuid::Uuid, _>("application_id").map(|u| u.to_string()).unwrap_or_default(),
        borrower_name:  row.try_get("borrower_name").unwrap_or_default(),
        requested_amount: row.try_get::<sqlx::types::BigDecimal, _>("requested_amount")
            .ok().and_then(|d| d.to_string().parse().ok()).unwrap_or(0.0),
        approved_amount: row.try_get::<Option<sqlx::types::BigDecimal>, _>("approved_amount")
            .unwrap_or(None).and_then(|d| d.to_string().parse().ok()),
        term_months: row.try_get("term_months").unwrap_or(0),
        interest_rate_pct: row.try_get::<sqlx::types::BigDecimal, _>("interest_rate_pct")
            .ok().and_then(|d| d.to_string().parse().ok()).unwrap_or(0.0),
        monthly_payment: row.try_get::<Option<sqlx::types::BigDecimal>, _>("monthly_payment")
            .unwrap_or(None).and_then(|d| d.to_string().parse().ok()),
        dti_ratio: row.try_get::<Option<sqlx::types::BigDecimal>, _>("dti_ratio")
            .unwrap_or(None).and_then(|d| d.to_string().parse().ok()),
        risk_score: row.try_get::<Option<sqlx::types::BigDecimal>, _>("risk_score")
            .unwrap_or(None).and_then(|d| d.to_string().parse().ok()),
        status: row.try_get("status").unwrap_or_default(),
        decision_reason: row.try_get::<Option<String>, _>("decision_reason").unwrap_or(None),
    }
}

#[derive(Debug, Deserialize)]
pub struct SubmitApplicationRequest {
    pub borrower_name:            String,
    pub borrower_id_number:        Option<String>,
    pub borrower_tenant_id:         Option<String>,
    pub requested_amount:            f64,
    pub purpose:                       Option<String>,
    pub term_months:                    i32,
    pub interest_rate_pct:                Option<f64>,
    pub declared_monthly_income:           Option<f64>,
    /// Optional client-generated key (same convention as ledger_widgets.rs's record_sale) - a
    /// retried POST with the same key returns the original application instead of creating a
    /// duplicate. Real gap this closes: this endpoint previously had no dedup at all - a plain
    /// INSERT with no idempotency check.
    pub idempotency_key:                  Option<String>,
}

pub async fn submit_application(
    State(state): State<AppState>,
    auth:         AuthUser,
    Json(req):    Json<SubmitApplicationRequest>,
) -> Result<(axum::http::StatusCode, Json<serde_json::Value>), AppError> {
    let tenant_id = require_tenant(&auth)?;
    require_institutional_tier(&auth)?;
    super::billing::require_active_subscription(&state.pg, &auth).await?;

    let idem_key = req.idempotency_key.as_deref().map(|k| crate::idempotency::scoped(tenant_id, k));
    if let Some(key) = &idem_key {
        match crate::idempotency::begin(&state.pg, "loan.submit_application", key).await.map_err(AppError::Internal)? {
            crate::idempotency::Outcome::Replay(status, body) => return Ok((status, Json(body))),
            crate::idempotency::Outcome::Conflict => return Err(AppError::Conflict(
                "A request with this idempotency key is already being processed".to_string()
            )),
            crate::idempotency::Outcome::Proceed => {}
        }
    }

    let result = submit_application_inner(&state, tenant_id, &req).await;

    if let Some(key) = &idem_key {
        match &result {
            Ok(summary) => {
                let body = serde_json::to_value(summary).unwrap_or(serde_json::Value::Null);
                crate::idempotency::complete(&state.pg, "loan.submit_application", key, axum::http::StatusCode::OK, &body).await;
            }
            Err(_) => {
                crate::idempotency::abandon(&state.pg, "loan.submit_application", key).await;
            }
        }
    }

    let summary = result?;
    Ok((axum::http::StatusCode::OK, Json(serde_json::to_value(summary).unwrap_or(serde_json::Value::Null))))
}

async fn submit_application_inner(
    state:     &AppState,
    tenant_id: &str,
    req:       &SubmitApplicationRequest,
) -> Result<LoanApplicationSummary, AppError> {
    if req.borrower_name.trim().is_empty() {
        return Err(AppError::Validation("borrower_name is required".to_string()));
    }
    if req.requested_amount <= 0.0 {
        return Err(AppError::Validation("requested_amount must be positive".to_string()));
    }
    if req.term_months <= 0 {
        return Err(AppError::Validation("term_months must be positive".to_string()));
    }

    let rate = req.interest_rate_pct.unwrap_or(13.0);
    let scored = score_application(
        &state.pg, req.requested_amount, rate, req.term_months,
        req.declared_monthly_income, req.borrower_tenant_id.as_deref(),
    ).await;

    let row = sqlx::query(
        "INSERT INTO loan_applications \
            (tenant_id, borrower_tenant_id, borrower_name, borrower_id_number, requested_amount, \
             purpose, term_months, interest_rate_pct, declared_monthly_income, \
             monthly_payment, dti_ratio, risk_score, status) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, 'submitted') \
         RETURNING application_id, borrower_name, requested_amount, approved_amount, term_months, \
                   interest_rate_pct, monthly_payment, dti_ratio, risk_score, status, decision_reason"
    )
    .bind(tenant_id)
    .bind(&req.borrower_tenant_id)
    .bind(&req.borrower_name)
    .bind(&req.borrower_id_number)
    .bind(req.requested_amount)
    .bind(&req.purpose)
    .bind(req.term_months)
    .bind(rate)
    .bind(req.declared_monthly_income)
    .bind(scored.monthly_payment)
    .bind(scored.dti_ratio)
    .bind(scored.risk_score)
    .fetch_one(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(row_to_summary(&row))
}

#[derive(Debug, Deserialize)]
pub struct ListApplicationsQuery {
    pub status: Option<String>,
}

pub async fn list_applications(
    State(state): State<AppState>,
    auth:         AuthUser,
    Query(q):     Query<ListApplicationsQuery>,
) -> Result<Json<Vec<LoanApplicationSummary>>, AppError> {
    let tenant_id = require_tenant(&auth)?;
    require_institutional_tier(&auth)?;

    let rows = match &q.status {
        Some(s) => sqlx::query(
            "SELECT application_id, borrower_name, requested_amount, approved_amount, term_months, \
                    interest_rate_pct, monthly_payment, dti_ratio, risk_score, status, decision_reason \
             FROM loan_applications WHERE tenant_id = $1 AND status = $2 ORDER BY created_at DESC LIMIT 200"
        ).bind(tenant_id).bind(s).fetch_all(&state.pg).await,
        None => sqlx::query(
            "SELECT application_id, borrower_name, requested_amount, approved_amount, term_months, \
                    interest_rate_pct, monthly_payment, dti_ratio, risk_score, status, decision_reason \
             FROM loan_applications WHERE tenant_id = $1 ORDER BY created_at DESC LIMIT 200"
        ).bind(tenant_id).fetch_all(&state.pg).await,
    }.map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.iter().map(row_to_summary).collect()))
}

#[derive(Debug, Deserialize)]
pub struct DecisionRequest {
    pub decision:         String, // 'approved' | 'declined' | 'under_review'
    pub approved_amount:   Option<f64>,
    pub decision_reason:    Option<String>,
}

/// The "credit committee approval queue" step: an underwriter (a real
/// authenticated institutional-tier user) records the decision.
/// Deliberately doesn't auto-approve based on risk_score alone - the
/// score is decision *support*, not a decision *maker*.
pub async fn record_decision(
    State(state):        State<AppState>,
    auth:                AuthUser,
    Path(application_id): Path<String>,
    Json(req):           Json<DecisionRequest>,
) -> Result<Json<LoanApplicationSummary>, AppError> {
    let tenant_id = require_tenant(&auth)?;
    require_institutional_tier(&auth)?;

    let valid_statuses = ["approved", "declined", "under_review"];
    if !valid_statuses.contains(&req.decision.as_str()) {
        return Err(AppError::Validation(format!(
            "decision must be one of {valid_statuses:?}"
        )));
    }

    let row = sqlx::query(
        "UPDATE loan_applications SET \
            status = $3, approved_amount = $4, decision_reason = $5, \
            assigned_underwriter = $6, decided_at = NOW() \
         WHERE application_id = $1::uuid AND tenant_id = $2 \
         RETURNING application_id, borrower_name, requested_amount, approved_amount, term_months, \
                   interest_rate_pct, monthly_payment, dti_ratio, risk_score, status, decision_reason"
    )
    .bind(&application_id)
    .bind(tenant_id)
    .bind(&req.decision)
    .bind(req.approved_amount)
    .bind(&req.decision_reason)
    .bind(auth.user_hash())
    .fetch_optional(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::NotFound("Loan application not found in this workspace".to_string()))?;

    // Model risk gap closed (task #354): a decline previously left only a
    // free-text decision_reason - nothing generated the structured,
    // factor-based statement fair-lending law expects for an adverse
    // action. Best-effort: a notice-generation failure must never fail
    // the underwriter's real decision that already committed above.
    if req.decision == "declined" {
        if let Err(e) = super::loan_fairness::generate_adverse_action_notice(&state.pg, &application_id, tenant_id).await {
            tracing::warn!("Failed to generate adverse-action notice for application {}: {}", application_id, e);
        }
    }

    Ok(Json(row_to_summary(&row)))
}
