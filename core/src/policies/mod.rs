// core/src/policies/mod.rs
//
// Track 2 Wave 1.10: Policy Engine — layered resolution (tenant policy ->
// user permissions -> runtime decision), built fresh and minimal directly
// in the live core/core-api path.
//
// Explicitly NOT built by resurrecting `swarms/governance` (its
// `policy.rs` is a 13-line stub; the crate has zero Cargo dependency from
// core/api and is the same dormant "System B" identified in Track 1) —
// same precedent as extending the live tool-registry system instead of
// the disconnected 404-agent TOML system there.
//
// Operates on `senti_core::self_model::policy_snapshot::PolicySnapshot` —
// the type already embedded in the live `MetaState` every pipeline request
// carries — rather than the richer `PolicyPackSnapshot` it's built from,
// so this plugs directly into `brain::pipeline::process` without needing
// to thread a second policy type through the whole request path.
// `PolicySnapshot` previously had no `allowed_capabilities`,
// `step_up_threshold_kes`, or `required_auth_level` fields at all (added
// alongside this module, in `self_model/policy_snapshot.rs`) — meaning the
// tenant's allow-list and step-up threshold were loaded from the DB into
// `LoadedContext.policy_pack` but never actually consulted anywhere once
// `MetaState` was built. This was a real, live enforcement gap, not just
// a missing nice-to-have.

use serde::{Deserialize, Serialize};
use crate::ports::policy_store::AuthLevel;
use crate::self_model::policy_snapshot::PolicySnapshot;

/// User-level layer: overrides the tenant policy layer for one specific
/// user. Sits between the tenant snapshot and the final runtime decision —
/// e.g. a specific user might be explicitly denied a capability their
/// tenant otherwise allows (a suspended employee), or have already
/// achieved a higher auth level this session than their tenant's floor.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserPermissions {
    pub user_hash:          String,
    pub denied_capabilities: Vec<String>,
    pub current_auth_level:  Option<AuthLevel>,
}

/// The specific action being evaluated, plus whatever runtime facts the
/// decision needs (an amount for step-up thresholds). Stays timezone-
/// agnostic — a caller that cares whether this is happening during
/// business hours checks `chronos_policy::OrganizationClock` upstream and
/// folds that into its own guard logic, this module doesn't need to know
/// about it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeContext {
    pub capability:  String,
    pub amount_kes:  Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum PolicyDecision {
    Allow,
    Deny { reason: String, layer: PolicyLayer },
    RequireApproval { reason: String },
    RequireStepUp { threshold_kes: f64 },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum PolicyLayer {
    KillSwitch,
    TenantBlockedCapabilities,
    TenantAllowedCapabilities,
    UserDenied,
}

/// Evaluate one action against the full layered stack, most-restrictive-
/// wins, stopping at the first Deny (a later layer can never overturn an
/// earlier Deny — that's the whole point of "layered," matching the
/// backlog's framing: "Kenyan Tax Policy -> EU GDPR -> Organization Policy
/// -> Department Policy -> User Permissions -> Runtime Decision"). This
/// first slice covers tenant + user + a runtime amount/step-up check;
/// jurisdiction-specific rule packs (Track 2 Wave 6's `jurisdictions/`
/// work) plug in as an earlier layer once that work lands, without
/// changing this function's shape — jurisdiction rules would just be
/// checked before the tenant layer, using the same Deny-short-circuits
/// pattern.
pub fn evaluate(
    policy: &PolicySnapshot,
    user:   &UserPermissions,
    ctx:    &RuntimeContext,
) -> PolicyDecision {
    // Layer 1: kill switches — an unconditional, tenant-wide emergency
    // block. Checked first because it's meant to override literally
    // everything else, including an otherwise-allowed capability.
    if policy.is_killed(&ctx.capability) {
        return PolicyDecision::Deny {
            reason: format!("capability '{}' is kill-switched", ctx.capability),
            layer: PolicyLayer::KillSwitch,
        };
    }

    // Layer 2: tenant-level explicit block list.
    if policy.is_blocked(&ctx.capability) {
        return PolicyDecision::Deny {
            reason: format!("capability '{}' is blocked by tenant policy", ctx.capability),
            layer: PolicyLayer::TenantBlockedCapabilities,
        };
    }

    // Layer 3: tenant-level allow list. An empty allowed_capabilities
    // list is treated as deny-all (fail-safe) rather than allow-all —
    // a policy pack that seeded with zero capabilities is a
    // misconfiguration, not an intentional "no restrictions" signal.
    if !policy.allowed_capabilities.iter().any(|c| c == &ctx.capability) {
        return PolicyDecision::Deny {
            reason: format!("capability '{}' is not in the tenant's allowed list", ctx.capability),
            layer: PolicyLayer::TenantAllowedCapabilities,
        };
    }

    // Layer 4: user-level explicit deny override.
    if user.denied_capabilities.iter().any(|c| c == &ctx.capability) {
        return PolicyDecision::Deny {
            reason: format!("capability '{}' is explicitly denied for user {}", ctx.capability, user.user_hash),
            layer: PolicyLayer::UserDenied,
        };
    }

    // Layer 5: approval requirement (tenant policy names this capability
    // as needing sign-off regardless of who's asking).
    if policy.needs_approval(&ctx.capability) {
        return PolicyDecision::RequireApproval {
            reason: format!("capability '{}' requires approval per tenant policy", ctx.capability),
        };
    }

    // Layer 6: runtime step-up check — an amount-gated action above the
    // tenant's step_up_threshold_kes needs a higher auth level than the
    // user has already achieved this session.
    if let (Some(amount), Some(threshold)) = (ctx.amount_kes, policy.step_up_threshold_kes) {
        if amount > threshold {
            let sufficient = matches!(
                user.current_auth_level,
                Some(AuthLevel::StepUp) | Some(AuthLevel::Hardware)
            );
            if !sufficient {
                return PolicyDecision::RequireStepUp { threshold_kes: threshold };
            }
        }
    }

    PolicyDecision::Allow
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_policy() -> PolicySnapshot {
        PolicySnapshot {
            version: 1,
            max_amount_kes: Some(5_000_000.0),
            requires_approval: vec!["fee:paye".to_string()],
            blocked_capabilities: vec!["compliance.aml_screen".to_string()],
            kill_switches: vec!["sacco.loan_decision".to_string()],
            jurisdiction: vec!["KE".to_string()],
            compliance_labels: vec![],
            audit_level: "full".to_string(),
            allowed_capabilities: vec!["payments.mpesa_stk_push".to_string(), "fee:paye".to_string()],
            step_up_threshold_kes: Some(500_000.0),
            required_auth_level: AuthLevel::Passkey,
        }
    }

    #[test]
    fn kill_switch_overrides_everything() {
        let policy = sample_policy();
        let user = UserPermissions { user_hash: "u1".into(), ..Default::default() };
        let ctx = RuntimeContext { capability: "sacco.loan_decision".into(), amount_kes: None };
        let decision = evaluate(&policy, &user, &ctx);
        assert!(matches!(decision, PolicyDecision::Deny { layer: PolicyLayer::KillSwitch, .. }));
    }

    #[test]
    fn blocked_capability_denied_even_if_not_kill_switched() {
        let policy = sample_policy();
        let user = UserPermissions { user_hash: "u1".into(), ..Default::default() };
        let ctx = RuntimeContext { capability: "compliance.aml_screen".into(), amount_kes: None };
        let decision = evaluate(&policy, &user, &ctx);
        assert!(matches!(decision, PolicyDecision::Deny { layer: PolicyLayer::TenantBlockedCapabilities, .. }));
    }

    #[test]
    fn not_in_allow_list_denied() {
        let policy = sample_policy();
        let user = UserPermissions { user_hash: "u1".into(), ..Default::default() };
        let ctx = RuntimeContext { capability: "banking.open_banking_balance".into(), amount_kes: None };
        let decision = evaluate(&policy, &user, &ctx);
        assert!(matches!(decision, PolicyDecision::Deny { layer: PolicyLayer::TenantAllowedCapabilities, .. }));
    }

    #[test]
    fn requires_approval_when_tenant_names_it() {
        let policy = sample_policy();
        let user = UserPermissions { user_hash: "u1".into(), ..Default::default() };
        let ctx = RuntimeContext { capability: "fee:paye".into(), amount_kes: None };
        let decision = evaluate(&policy, &user, &ctx);
        assert!(matches!(decision, PolicyDecision::RequireApproval { .. }));
    }

    #[test]
    fn amount_over_threshold_needs_step_up() {
        let policy = sample_policy();
        let user = UserPermissions { user_hash: "u1".into(), current_auth_level: Some(AuthLevel::Basic), ..Default::default() };
        let ctx = RuntimeContext { capability: "payments.mpesa_stk_push".into(), amount_kes: Some(600_000.0) };
        let decision = evaluate(&policy, &user, &ctx);
        assert!(matches!(decision, PolicyDecision::RequireStepUp { threshold_kes } if threshold_kes == 500_000.0));
    }

    #[test]
    fn step_up_already_achieved_allows_high_amount() {
        let policy = sample_policy();
        let user = UserPermissions { user_hash: "u1".into(), current_auth_level: Some(AuthLevel::StepUp), ..Default::default() };
        let ctx = RuntimeContext { capability: "payments.mpesa_stk_push".into(), amount_kes: Some(600_000.0) };
        let decision = evaluate(&policy, &user, &ctx);
        assert_eq!(decision, PolicyDecision::Allow);
    }

    #[test]
    fn low_amount_allowed_without_step_up() {
        let policy = sample_policy();
        let user = UserPermissions { user_hash: "u1".into(), ..Default::default() };
        let ctx = RuntimeContext { capability: "payments.mpesa_stk_push".into(), amount_kes: Some(1_000.0) };
        let decision = evaluate(&policy, &user, &ctx);
        assert_eq!(decision, PolicyDecision::Allow);
    }
}
