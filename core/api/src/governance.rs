// core/api/src/governance.rs
//
// Track 2 Wave 6: Governance Center + jurisdictions — extends the Policy
// Engine (Wave 1.10) with jurisdiction-specific rule packs as the
// earliest layer, exactly as core::policies::evaluate's own doc comment
// already anticipated ("jurisdiction rules would just be checked before
// the tenant layer, using the same Deny-short-circuits pattern").
// core::policies::evaluate itself stays a pure, DB-free function; this
// module is the DB-aware wrapper that loads jurisdiction rules and calls
// it.

use axum::extract::State;
use axum::Json;
use serde::Deserialize;
use senti_core::policies::{PolicyDecision, PolicyLayer, RuntimeContext, UserPermissions};
use senti_core::self_model::policy_snapshot::PolicySnapshot;
use crate::{AppState, error::AppError, auth::Claims};

/// Evaluate jurisdiction rules first; only if none fire, fall through to
/// the tenant/user/runtime layers `senti_core::policies::evaluate`
/// already implements.
pub async fn evaluate_with_jurisdiction(
    jurisdictions: &[String],
    policy: &PolicySnapshot,
    user: &UserPermissions,
    ctx: &RuntimeContext,
    pg: &sqlx::PgPool,
) -> Result<PolicyDecision, sqlx::Error> {
    for code in jurisdictions {
        let rules = sqlx::query!(
            r#"SELECT rule_name, action, reason FROM jurisdiction_rules
               WHERE jurisdiction_code = $1 AND is_active = TRUE
                 AND (applies_to_capability IS NULL OR applies_to_capability = $2)"#,
            code, ctx.capability,
        )
        .fetch_all(pg)
        .await?;

        for rule in rules {
            let decision = match rule.action.as_str() {
                "deny" => Some(PolicyDecision::Deny {
                    reason: format!("[{} jurisdiction rule '{}'] {}", code, rule.rule_name, rule.reason),
                    layer: PolicyLayer::TenantBlockedCapabilities,
                }),
                "require_approval" => Some(PolicyDecision::RequireApproval {
                    reason: format!("[{} jurisdiction rule '{}'] {}", code, rule.rule_name, rule.reason),
                }),
                "require_step_up" => Some(PolicyDecision::RequireStepUp { threshold_kes: 0.0 }),
                _ => None,
            };
            if let Some(d) = decision {
                return Ok(d);
            }
        }
    }

    Ok(senti_core::policies::evaluate(policy, user, ctx))
}

#[derive(Debug, Deserialize)]
pub struct AddJurisdictionRulePayload {
    pub jurisdiction_code:      String,
    pub rule_name:              String,
    pub applies_to_capability:  Option<String>,
    pub action:                 String, // deny|require_approval|require_step_up
    pub reason:                 String,
}

/// Real gap closed (task #333): this handler previously took a `Claims`
/// param and never read it — any authenticated caller of any tier could
/// change platform-wide jurisdiction policy (deny/require_approval/
/// require_step_up per country), with no role check and no maker-checker
/// gate, despite this having the same blast radius as a credit-limit or
/// journal-reversal change (both of which ARE gated). Fixed on two
/// layers: (1) staff-only role check here, (2) the maker-checker
/// middleware (routes.rs) now requires a valid `approval_token` for this
/// route, consuming a real `approval_requests` row created via
/// POST /api/v2/approvals with operation_type "jurisdiction_rule_change".
pub async fn add_jurisdiction_rule(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<AddJurisdictionRulePayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    if claims.tier != "staff" {
        return Err(AppError::Auth("Changing jurisdiction rules requires staff authentication".to_string()));
    }

    let rule_id = uuid::Uuid::new_v4();
    sqlx::query!(
        r#"INSERT INTO jurisdiction_rules (rule_id, jurisdiction_code, rule_name, applies_to_capability, action, reason)
           VALUES ($1, $2, $3, $4, $5, $6)
           ON CONFLICT (jurisdiction_code, rule_name) DO UPDATE SET
               applies_to_capability = EXCLUDED.applies_to_capability,
               action = EXCLUDED.action, reason = EXCLUDED.reason"#,
        rule_id, payload.jurisdiction_code, payload.rule_name, payload.applies_to_capability, payload.action, payload.reason,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({ "rule_id": rule_id, "status": "registered" })))
}

pub async fn list_jurisdiction_rules(
    State(state): State<AppState>,
    _claims: Claims,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    let rows = sqlx::query!(
        "SELECT rule_id, jurisdiction_code, rule_name, applies_to_capability, action, is_active FROM jurisdiction_rules ORDER BY jurisdiction_code, rule_name",
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| serde_json::json!({
        "rule_id": r.rule_id, "jurisdiction_code": r.jurisdiction_code, "rule_name": r.rule_name,
        "applies_to_capability": r.applies_to_capability, "action": r.action, "is_active": r.is_active,
    })).collect()))
}

#[derive(Debug, Deserialize)]
pub struct CheckPolicyPayload {
    pub capability:  String,
    pub amount_kes:  Option<f64>,
}

/// Direct evaluation endpoint — mostly for admin testing/verification of
/// a jurisdiction+tenant policy combination without needing to actually
/// attempt the underlying action through the chat pipeline.
pub async fn check_policy(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<CheckPolicyPayload>,
) -> Result<Json<PolicyDecision>, AppError> {
    let policy_pack = crate::policy::store::load_tenant_policy(
        claims.tenant_id.as_deref().unwrap_or("default_personal"), &state.pg,
    ).await;

    let policy = PolicySnapshot {
        version: policy_pack.version,
        max_amount_kes: policy_pack.max_loan_amount,
        requires_approval: policy_pack.requires_approval.clone(),
        blocked_capabilities: policy_pack.blocked_tools.clone(),
        kill_switches: vec![],
        jurisdiction: policy_pack.jurisdiction.clone(),
        compliance_labels: policy_pack.regulatory_regime.clone(),
        audit_level: policy_pack.audit_level.clone(),
        allowed_capabilities: policy_pack.allowed_capabilities.clone(),
        step_up_threshold_kes: policy_pack.step_up_threshold_kes,
        required_auth_level: policy_pack.required_auth_level.clone(),
    };
    let user = UserPermissions { user_hash: claims.sub.clone(), ..Default::default() };
    let ctx = RuntimeContext { capability: payload.capability, amount_kes: payload.amount_kes };

    let decision = evaluate_with_jurisdiction(&policy.jurisdiction, &policy, &user, &ctx, &state.pg)
        .await
        .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(decision))
}

// ---------------------------------------------------------------------
// Risk register + change management (task #352)
//
// Real gap closed: the platform had real maker-checker gates for specific
// high-risk actions (jurisdiction rule changes, credit limits, journal
// reversals) but nothing tracked risk as a standing inventory, and
// nothing recorded a rollback plan + approval linkage for infra/config
// changes. Both are staff-only: this is an internal governance surface,
// not something any tenant should read or write.
// ---------------------------------------------------------------------

fn require_staff(claims: &Claims) -> Result<(), AppError> {
    if claims.tier != "staff" {
        return Err(AppError::Auth("Governance records require staff authentication".to_string()));
    }
    Ok(())
}

#[derive(Debug, Deserialize)]
pub struct CreateRiskPayload {
    pub title:          String,
    pub description:    String,
    pub category:       String,
    pub likelihood:     i32,
    pub impact:         i32,
    pub owner:          String,
    pub mitigation:     Option<String>,
    pub linked_finding:  Option<String>,
    pub review_due_at:  Option<chrono::DateTime<chrono::Utc>>,
}

/// POST /api/v2/admin/governance/risks — add a risk to the standing
/// register. likelihood/impact are 1-5 each; risk_score is DB-computed
/// (GENERATED ALWAYS AS likelihood*impact) so it can never drift from the
/// two inputs it's derived from.
pub async fn create_risk(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<CreateRiskPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    require_staff(&claims)?;
    if !(1..=5).contains(&payload.likelihood) || !(1..=5).contains(&payload.impact) {
        return Err(AppError::Validation("likelihood and impact must each be between 1 and 5".to_string()));
    }

    let row = sqlx::query!(
        r#"INSERT INTO risk_register (title, description, category, likelihood, impact, owner, mitigation, linked_finding, review_due_at, created_by)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
           RETURNING risk_id, risk_score"#,
        payload.title, payload.description, payload.category, payload.likelihood, payload.impact,
        payload.owner, payload.mitigation, payload.linked_finding, payload.review_due_at, claims.sub,
    )
    .fetch_one(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({ "risk_id": row.risk_id, "risk_score": row.risk_score })))
}

#[derive(Debug, Deserialize)]
pub struct UpdateRiskPayload {
    pub status:      Option<String>,
    pub mitigation:  Option<String>,
    pub likelihood:  Option<i32>,
    pub impact:      Option<i32>,
}

/// PATCH /api/v2/admin/governance/risks/:risk_id — the register is a
/// living document: status/mitigation/scoring change as work happens,
/// not just at creation time.
pub async fn update_risk(
    State(state): State<AppState>,
    claims: Claims,
    axum::extract::Path(risk_id): axum::extract::Path<uuid::Uuid>,
    Json(payload): Json<UpdateRiskPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    require_staff(&claims)?;
    if let Some(l) = payload.likelihood { if !(1..=5).contains(&l) { return Err(AppError::Validation("likelihood must be between 1 and 5".to_string())); } }
    if let Some(i) = payload.impact { if !(1..=5).contains(&i) { return Err(AppError::Validation("impact must be between 1 and 5".to_string())); } }

    let updated = sqlx::query!(
        r#"UPDATE risk_register SET
               status     = COALESCE($1, status),
               mitigation = COALESCE($2, mitigation),
               likelihood = COALESCE($3, likelihood),
               impact     = COALESCE($4, impact),
               updated_at = NOW()
           WHERE risk_id = $5
           RETURNING risk_id, risk_score, status"#,
        payload.status, payload.mitigation, payload.likelihood, payload.impact, risk_id,
    )
    .fetch_optional(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::NotFound("risk not found".to_string()))?;

    Ok(Json(serde_json::json!({ "risk_id": updated.risk_id, "risk_score": updated.risk_score, "status": updated.status })))
}

/// GET /api/v2/admin/governance/risks — real risk inventory, highest
/// score first, so the most urgent open risks surface without a client
/// needing to sort.
pub async fn list_risks(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    require_staff(&claims)?;
    let rows = sqlx::query!(
        r#"SELECT risk_id, title, category, likelihood, impact, risk_score, owner, status, mitigation, review_due_at, created_at
           FROM risk_register ORDER BY (status = 'closed'), risk_score DESC, created_at DESC LIMIT 200"#,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| serde_json::json!({
        "risk_id": r.risk_id, "title": r.title, "category": r.category,
        "likelihood": r.likelihood, "impact": r.impact, "risk_score": r.risk_score,
        "owner": r.owner, "status": r.status, "mitigation": r.mitigation,
        "review_due_at": r.review_due_at, "created_at": r.created_at,
    })).collect()))
}

#[derive(Debug, Deserialize)]
pub struct CreateChangeRequestPayload {
    pub title:          String,
    pub description:    String,
    pub category:       String,
    pub risk_level:     Option<String>,
    pub rollback_plan:  String,
    pub planned_at:     Option<chrono::DateTime<chrono::Utc>>,
    pub linked_risk_id: Option<uuid::Uuid>,
    /// Optional: link to an approval already raised via POST
    /// /api/v2/approvals (operation_type 'change_request') so this
    /// change record and the real maker-checker decision on it stay tied
    /// together instead of duplicating an approval workflow here.
    pub approval_request_id: Option<uuid::Uuid>,
}

/// POST /api/v2/admin/governance/changes — a real change-management
/// record: what's changing, the rollback plan (required, not optional -
/// a change with no stated rollback plan is exactly the audit gap this
/// closes), and its link to the actual approval decision.
pub async fn create_change_request(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<CreateChangeRequestPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    require_staff(&claims)?;
    if payload.rollback_plan.trim().is_empty() {
        return Err(AppError::Validation("rollback_plan is required - a change with no rollback plan is the gap this record exists to close".to_string()));
    }

    let row = sqlx::query!(
        r#"INSERT INTO change_requests (title, description, category, risk_level, rollback_plan, planned_at, linked_risk_id, approval_request_id, requested_by)
           VALUES ($1, $2, $3, COALESCE($4, 'medium'), $5, $6, $7, $8, $9)
           RETURNING change_id"#,
        payload.title, payload.description, payload.category, payload.risk_level, payload.rollback_plan,
        payload.planned_at, payload.linked_risk_id, payload.approval_request_id, claims.sub,
    )
    .fetch_one(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({ "change_id": row.change_id, "status": "pending" })))
}

#[derive(Debug, Deserialize)]
pub struct UpdateChangeRequestPayload {
    pub status: String, // approved|rejected|executed|rolled_back
}

/// The only status a change request may move to `to` from (`to` is already validated).
fn required_prior_change_status(to: &str) -> &'static str {
    match to {
        "executed" => "approved",
        "rolled_back" => "executed",
        _ => "pending", // approved | rejected
    }
}

/// PATCH /api/v2/admin/governance/changes/:change_id — real status
/// transitions. 'executed'/'rolled_back' stamp their own timestamp so
/// "how long did this change take from approval to execution" and "was
/// it rolled back" are both queryable facts, not something reconstructed
/// from chat logs after the fact.
pub async fn update_change_request(
    State(state): State<AppState>,
    claims: Claims,
    axum::extract::Path(change_id): axum::extract::Path<uuid::Uuid>,
    Json(payload): Json<UpdateChangeRequestPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    require_staff(&claims)?;
    let valid = ["approved", "rejected", "executed", "rolled_back"];
    if !valid.contains(&payload.status.as_str()) {
        return Err(AppError::Validation(format!("status must be one of {:?}", valid)));
    }

    // P0-8: a real state machine, enforced in the UPDATE itself so concurrent calls cannot both win:
    //   pending -> approved | rejected,   approved -> executed,   executed -> rolled_back.
    // Before, any status could be set from any other (a rejected change marked executed, an executed change
    // re-executed with a new executed_by/executed_at), which defeats the record this table exists to keep.
    let from = required_prior_change_status(&payload.status);
    let row: Option<(uuid::Uuid, String)> = match payload.status.as_str() {
        "executed" => sqlx::query!(
            "UPDATE change_requests SET status = $1, executed_at = NOW(), executed_by = $2 \
             WHERE change_id = $3 AND status = $4 RETURNING change_id, status",
            payload.status, claims.sub, change_id, from,
        ).fetch_optional(&state.pg).await
            .map(|r| r.map(|r| (r.change_id, r.status))),
        "rolled_back" => sqlx::query!(
            "UPDATE change_requests SET status = $1, rolled_back_at = NOW() \
             WHERE change_id = $2 AND status = $3 RETURNING change_id, status",
            payload.status, change_id, from,
        ).fetch_optional(&state.pg).await
            .map(|r| r.map(|r| (r.change_id, r.status))),
        _ => sqlx::query!(
            "UPDATE change_requests SET status = $1 WHERE change_id = $2 AND status = $3 RETURNING change_id, status",
            payload.status, change_id, from,
        ).fetch_optional(&state.pg).await
            .map(|r| r.map(|r| (r.change_id, r.status))),
    }
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    let Some((change_id, status)) = row else {
        let current: Option<String> = sqlx::query_scalar("SELECT status FROM change_requests WHERE change_id = $1")
            .bind(change_id)
            .fetch_optional(&state.pg).await
            .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
        return Err(match current {
            Some(cur) => AppError::Conflict(format!(
                "change request is '{cur}'; it can only become '{}' from '{from}'", payload.status
            )),
            None => AppError::NotFound("change request not found".to_string()),
        });
    };

    Ok(Json(serde_json::json!({ "change_id": change_id, "status": status })))
}

/// GET /api/v2/admin/governance/changes — real change history, most
/// recent first.
pub async fn list_change_requests(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    require_staff(&claims)?;
    let rows = sqlx::query!(
        r#"SELECT change_id, title, category, risk_level, status, rollback_plan, planned_at, executed_at, rolled_back_at, requested_by, created_at
           FROM change_requests ORDER BY created_at DESC LIMIT 200"#,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| serde_json::json!({
        "change_id": r.change_id, "title": r.title, "category": r.category, "risk_level": r.risk_level,
        "status": r.status, "rollback_plan": r.rollback_plan, "planned_at": r.planned_at,
        "executed_at": r.executed_at, "rolled_back_at": r.rolled_back_at,
        "requested_by": r.requested_by, "created_at": r.created_at,
    })).collect()))
}

#[cfg(test)]
mod tests {
    use super::required_prior_change_status;

    // P0-8: the change-request state machine. Each target has exactly one legal starting state.
    #[test]
    fn change_request_transitions() {
        assert_eq!(required_prior_change_status("approved"), "pending");
        assert_eq!(required_prior_change_status("rejected"), "pending");
        assert_eq!(required_prior_change_status("executed"), "approved");
        assert_eq!(required_prior_change_status("rolled_back"), "executed");
    }
}
