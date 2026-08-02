// core/api/src/api/handlers/loan_fairness.rs
//
// Model risk management (tasks #353/#354): loan_origination.rs already
// keeps a human underwriter as the real decision-maker (record_decision's
// own comment: "the score is decision support, not a decision maker") -
// that satisfies the human-in-the-loop requirement for adverse AI-assisted
// decisions already, so this module doesn't rebuild it. What it adds:
//
// 1. Disparate-impact auditing (four-fifths/80% rule, the real EEOC-
//    originated standard fair-lending examiners use) over the real
//    dimensions loan_applications actually has - see the migration's own
//    header comment on why protected-characteristic fields aren't
//    silently added here.
// 2. Structured adverse-action notices generated from the real scoring
//    factors that were computed for a declined application, not a
//    generic template.

use axum::{Json, extract::{State, Path}};
use serde::Serialize;
use crate::{AppState, error::AppError};
use crate::auth::extractor::AuthUser;
use super::workspace_config::{require_tenant, require_institutional_tier};

const FOUR_FIFTHS_THRESHOLD: f64 = 0.8;

struct DimensionGroup {
    group_value:  String,
    total:        i64,
    approved:     i64,
}

/// Real, fixed allowlist of grouping expressions - never built from
/// request input, so there's no SQL injection surface despite the
/// dynamic query string.
fn grouping_sql(dimension: &str) -> Result<&'static str, AppError> {
    match dimension {
        "has_verified_ledger" => Ok("CASE WHEN borrower_tenant_id IS NOT NULL THEN 'verified_ledger' ELSE 'self_declared_only' END"),
        "purpose" => Ok("COALESCE(NULLIF(TRIM(purpose), ''), 'unspecified')"),
        "amount_band" => Ok("CASE \
            WHEN requested_amount < 50000 THEN 'under_50k' \
            WHEN requested_amount < 200000 THEN '50k_to_200k' \
            WHEN requested_amount < 1000000 THEN '200k_to_1m' \
            ELSE 'over_1m' END"),
        other => Err(AppError::Validation(format!(
            "unknown fairness grouping dimension '{other}' - must be one of has_verified_ledger, purpose, amount_band"
        ))),
    }
}

async fn compute_groups(pool: &sqlx::PgPool, tenant_id: &str, dimension: &str) -> Result<Vec<DimensionGroup>, AppError> {
    let group_expr = grouping_sql(dimension)?;
    let sql = format!(
        "SELECT {group_expr} AS group_value, \
                COUNT(*) AS total, \
                COUNT(*) FILTER (WHERE status = 'approved') AS approved \
         FROM loan_applications \
         WHERE tenant_id = $1 AND status IN ('approved', 'declined') \
         GROUP BY 1"
    );
    let rows = sqlx::query(&sql)
        .bind(tenant_id)
        .fetch_all(pool)
        .await
        .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    use sqlx::Row;
    Ok(rows.into_iter().map(|r| DimensionGroup {
        group_value: r.try_get("group_value").unwrap_or_default(),
        total:       r.try_get("total").unwrap_or(0),
        approved:    r.try_get("approved").unwrap_or(0),
    }).collect())
}

#[derive(Debug, Serialize)]
pub struct FairnessAuditResult {
    pub dimension:                String,
    pub reference_group:           String,
    pub reference_approval_rate:    f64,
    pub groups: Vec<FairnessGroupResult>,
}

#[derive(Debug, Serialize)]
pub struct FairnessGroupResult {
    pub group_value:      String,
    pub applications_count: i64,
    pub approval_rate:       f64,
    pub impact_ratio:         f64,
    pub flagged:                bool,
}

/// Real four-fifths-rule computation: the reference group is whichever
/// real group has the highest approval rate (with at least one decided
/// application) - every other group's impact_ratio is its own rate
/// divided by that reference. impact_ratio < 0.8 is the actual legal
/// threshold fair-lending examiners use to flag disparate impact for
/// further investigation (it is not itself proof of discrimination -
/// exactly why this persists as a flag for human review, not an
/// automatic action).
async fn audit_dimension(pool: &sqlx::PgPool, tenant_id: &str, dimension: &str) -> Result<Option<FairnessAuditResult>, AppError> {
    let groups = compute_groups(pool, tenant_id, dimension).await?;
    let with_rates: Vec<(String, i64, i64, f64)> = groups.into_iter()
        .filter(|g| g.total > 0)
        .map(|g| {
            let rate = g.approved as f64 / g.total as f64;
            (g.group_value, g.total, g.approved, rate)
        })
        .collect();

    if with_rates.len() < 2 {
        // Need at least two real groups with decided applications for a
        // comparison to mean anything - not a fabricated result.
        return Ok(None);
    }

    let (reference_group, _, _, reference_rate) = with_rates.iter()
        .max_by(|a, b| a.3.partial_cmp(&b.3).unwrap_or(std::cmp::Ordering::Equal))
        .cloned()
        .expect("checked len >= 2 above");

    let group_results: Vec<FairnessGroupResult> = with_rates.iter().map(|(value, total, _, rate)| {
        let impact_ratio = if reference_rate > 0.0 { rate / reference_rate } else { 1.0 };
        FairnessGroupResult {
            group_value: value.clone(),
            applications_count: *total,
            approval_rate: *rate,
            impact_ratio,
            flagged: impact_ratio < FOUR_FIFTHS_THRESHOLD && value != &reference_group,
        }
    }).collect();

    Ok(Some(FairnessAuditResult {
        dimension: dimension.to_string(),
        reference_group,
        reference_approval_rate: reference_rate,
        groups: group_results,
    }))
}

/// POST /api/v2/institutional/loans/fairness-audit — runs the real
/// disparate-impact audit across all three real dimensions and persists
/// every result (not just flagged ones - a clean audit is itself a real,
/// reviewable fact) to loan_fairness_audits.
pub async fn run_fairness_audit(
    State(state): State<AppState>,
    auth:         AuthUser,
) -> Result<Json<Vec<FairnessAuditResult>>, AppError> {
    let tenant_id = require_tenant(&auth)?;
    require_institutional_tier(&auth)?;

    let mut results = Vec::new();
    for dimension in ["has_verified_ledger", "purpose", "amount_band"] {
        if let Some(audit) = audit_dimension(&state.pg, tenant_id, dimension).await? {
            for group in &audit.groups {
                let _ = sqlx::query(
                    "INSERT INTO loan_fairness_audits \
                        (tenant_id, grouping_dimension, group_value, applications_count, approval_rate, \
                         reference_group, reference_approval_rate, impact_ratio, flagged) \
                     VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)"
                )
                .bind(tenant_id)
                .bind(&audit.dimension)
                .bind(&group.group_value)
                .bind(group.applications_count as i32)
                .bind(group.approval_rate)
                .bind(&audit.reference_group)
                .bind(audit.reference_approval_rate)
                .bind(group.impact_ratio)
                .bind(group.flagged)
                .execute(&state.pg)
                .await;

                if group.flagged {
                    tracing::warn!(
                        tenant_id = %tenant_id, dimension = %audit.dimension, group = %group.group_value,
                        impact_ratio = group.impact_ratio,
                        "Loan fairness audit: disparate impact flagged (four-fifths rule)"
                    );
                }
            }
            results.push(audit);
        }
    }

    Ok(Json(results))
}

/// GET /api/v2/institutional/loans/fairness-audit/history — real audit
/// trail, most recent first.
pub async fn list_fairness_audits(
    State(state): State<AppState>,
    auth:         AuthUser,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    let tenant_id = require_tenant(&auth)?;
    require_institutional_tier(&auth)?;

    let rows = sqlx::query(
        "SELECT audit_id, grouping_dimension, group_value, applications_count, approval_rate, \
                reference_group, reference_approval_rate, impact_ratio, flagged, run_at \
         FROM loan_fairness_audits WHERE tenant_id = $1 ORDER BY run_at DESC LIMIT 200"
    )
    .bind(tenant_id)
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    use sqlx::Row;
    Ok(Json(rows.into_iter().map(|r| serde_json::json!({
        "audit_id": r.try_get::<uuid::Uuid, _>("audit_id").map(|u| u.to_string()).unwrap_or_default(),
        "grouping_dimension": r.try_get::<String, _>("grouping_dimension").unwrap_or_default(),
        "group_value": r.try_get::<String, _>("group_value").unwrap_or_default(),
        "applications_count": r.try_get::<i32, _>("applications_count").unwrap_or(0),
        "approval_rate": r.try_get::<f64, _>("approval_rate").unwrap_or(0.0),
        "reference_group": r.try_get::<String, _>("reference_group").unwrap_or_default(),
        "impact_ratio": r.try_get::<f64, _>("impact_ratio").unwrap_or(0.0),
        "flagged": r.try_get::<bool, _>("flagged").unwrap_or(false),
        "run_at": r.try_get::<chrono::DateTime<chrono::Utc>, _>("run_at").ok(),
    })).collect()))
}

/// Called from loan_origination.rs::record_decision when a decision is
/// 'declined' - generates the real, structured adverse-action notice from
/// the actual scoring factors already computed at submission time (not a
/// generic "you were declined" message). Kept as a plain internal
/// function (not an HTTP handler) since it's always a side effect of a
/// real decision, never an independent action a caller should trigger by
/// itself.
pub async fn generate_adverse_action_notice(
    pool:           &sqlx::PgPool,
    application_id: &str,
    tenant_id:      &str,
) -> Result<(), sqlx::Error> {
    use sqlx::Row;
    let row = sqlx::query(
        "SELECT dti_ratio, risk_score, declared_monthly_income, borrower_tenant_id, requested_amount \
         FROM loan_applications WHERE application_id = $1::uuid AND tenant_id = $2"
    )
    .bind(application_id)
    .bind(tenant_id)
    .fetch_optional(pool)
    .await?;

    let Some(row) = row else { return Ok(()); };

    let dti_ratio: Option<sqlx::types::BigDecimal> = row.try_get("dti_ratio").unwrap_or(None);
    let risk_score: Option<sqlx::types::BigDecimal> = row.try_get("risk_score").unwrap_or(None);
    let declared_income: Option<sqlx::types::BigDecimal> = row.try_get("declared_monthly_income").unwrap_or(None);
    let borrower_tenant_id: Option<String> = row.try_get("borrower_tenant_id").unwrap_or(None);

    let dti_f: f64 = dti_ratio.as_ref().and_then(|d| d.to_string().parse().ok()).unwrap_or(0.0);

    // Real, ordered principal reasons derived from the actual factors
    // score_application weighted - not a fixed boilerplate list. Mirrors
    // the real scoring logic in loan_origination.rs::score_application.
    let mut reasons = Vec::new();
    if declared_income.is_none() {
        reasons.push("No verifiable monthly income was declared for this application".to_string());
    } else if dti_f > 0.60 {
        reasons.push(format!("Debt-to-income ratio of {:.0}% exceeds the acceptable threshold", dti_f * 100.0));
    } else if dti_f > 0.50 {
        reasons.push(format!("Debt-to-income ratio of {:.0}% is above the preferred range", dti_f * 100.0));
    }
    if borrower_tenant_id.is_none() {
        reasons.push("No verified transaction/ledger history was available to support the application".to_string());
    }
    if reasons.is_empty() {
        reasons.push("Overall risk assessment did not meet this institution's underwriting criteria".to_string());
    }

    sqlx::query(
        "INSERT INTO adverse_action_notices \
            (application_id, tenant_id, principal_reasons, risk_score_at_decision, dti_ratio_at_decision) \
         VALUES ($1::uuid, $2, $3, $4, $5)"
    )
    .bind(application_id)
    .bind(tenant_id)
    .bind(&reasons)
    .bind(&risk_score)
    .bind(&dti_ratio)
    .execute(pool)
    .await?;

    Ok(())
}

/// GET /api/v2/institutional/loans/:application_id/adverse-action-notice
/// — the lending institution's own compliance-record view of a notice
/// it's required to be able to produce.
pub async fn get_adverse_action_notice(
    State(state):        State<AppState>,
    auth:                AuthUser,
    Path(application_id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = require_tenant(&auth)?;
    require_institutional_tier(&auth)?;

    use sqlx::Row;
    let row = sqlx::query(
        "SELECT notice_id, principal_reasons, risk_score_at_decision, dti_ratio_at_decision, generated_at \
         FROM adverse_action_notices WHERE application_id = $1::uuid AND tenant_id = $2 \
         ORDER BY generated_at DESC LIMIT 1"
    )
    .bind(&application_id)
    .bind(tenant_id)
    .fetch_optional(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::NotFound("No adverse-action notice exists for this application".to_string()))?;

    sqlx::query("UPDATE adverse_action_notices SET acknowledged_at = NOW() WHERE notice_id = $1 AND acknowledged_at IS NULL")
        .bind(row.try_get::<uuid::Uuid, _>("notice_id").ok())
        .execute(&state.pg)
        .await
        .ok();

    Ok(Json(serde_json::json!({
        "notice_id": row.try_get::<uuid::Uuid, _>("notice_id").map(|u| u.to_string()).unwrap_or_default(),
        "principal_reasons": row.try_get::<Vec<String>, _>("principal_reasons").unwrap_or_default(),
        "risk_score_at_decision": row.try_get::<Option<sqlx::types::BigDecimal>, _>("risk_score_at_decision")
            .unwrap_or(None).and_then(|d| d.to_string().parse::<f64>().ok()),
        "dti_ratio_at_decision": row.try_get::<Option<sqlx::types::BigDecimal>, _>("dti_ratio_at_decision")
            .unwrap_or(None).and_then(|d| d.to_string().parse::<f64>().ok()),
        "generated_at": row.try_get::<chrono::DateTime<chrono::Utc>, _>("generated_at").ok(),
    })))
}
