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

pub async fn add_jurisdiction_rule(
    State(state): State<AppState>,
    _claims: Claims,
    Json(payload): Json<AddJurisdictionRulePayload>,
) -> Result<Json<serde_json::Value>, AppError> {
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
