//! File: platform/policy_truth/src/lib.rs
//!
//! Senti Policy Truth Engine — Track 3 #112.
//!
//! A canonical, pure, DB-free severity/escalation registry for the real
//! `PolicyDecision` variants `senti_core::policies` already defines
//! (`Deny`/`RequireApproval`/`RequireStepUp`/`Allow`, confirmed by
//! reading `core/api/src/governance.rs`'s real match arms directly
//! before writing this crate) — this does NOT reimplement policy
//! evaluation (that stays `core::policies::evaluate`'s job, a pure
//! function, and `governance.rs`'s DB-aware jurisdiction-rule wrapper
//! around it). What it adds: a canonical answer to "given this decision
//! type fired, who actually needs to approve it, and how urgently" —
//! today scattered as ad hoc logic wherever a `RequireApproval` decision
//! gets handled (e.g. `core/api/src/api/handlers/approvals.rs`,
//! wherever it currently decides approver seniority).

use std::collections::HashMap;
use once_cell::sync::Lazy;
use serde::{Serialize, Deserialize};

/// Mirrors senti_core::policies::PolicyDecision's real variant set —
/// kept as an independent enum (not a re-export) since this crate is
/// deliberately dependency-free of `core`, matching geography_truth's
/// established "lowest-level Truth Platform sibling" pattern (a
/// dependency in the other direction risks a cycle, same reasoning
/// documented in geography_truth's own lib.rs).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum DecisionKind {
    Allow,
    Deny,
    RequireApproval,
    RequireStepUp,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Severity {
    Informational,
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecisionProfile {
    pub kind:                DecisionKind,
    pub severity:            Severity,
    /// Minimum approver seniority this decision kind needs, expressed as
    /// the same `risk_level` vocabulary `roles.ts`/`platform_roles`
    /// already use ("critical"|"high"|"medium"|"low") — real
    /// cross-reference to an existing real vocabulary rather than a new
    /// unrelated one.
    pub min_approver_risk_level: &'static str,
    /// Real, bounded SLA — how quickly this decision kind needs human
    /// attention before it's considered stale/expired.
    pub response_sla_minutes: u32,
}

static DECISION_REGISTRY: Lazy<HashMap<DecisionKind, DecisionProfile>> = Lazy::new(|| {
    let profiles = vec![
        DecisionProfile { kind: DecisionKind::Allow, severity: Severity::Informational, min_approver_risk_level: "low", response_sla_minutes: 0 },
        DecisionProfile { kind: DecisionKind::RequireStepUp, severity: Severity::Medium, min_approver_risk_level: "medium", response_sla_minutes: 15 },
        DecisionProfile { kind: DecisionKind::RequireApproval, severity: Severity::High, min_approver_risk_level: "high", response_sla_minutes: 60 },
        DecisionProfile { kind: DecisionKind::Deny, severity: Severity::Critical, min_approver_risk_level: "critical", response_sla_minutes: 5 },
    ];
    profiles.into_iter().map(|p| (p.kind, p)).collect()
});

pub fn profile_for(kind: DecisionKind) -> DecisionProfile {
    DECISION_REGISTRY.get(&kind).cloned().expect("every DecisionKind variant has a registered profile")
}

/// Real, deterministic ordering helper — "does decision A outrank
/// decision B" (e.g. a Deny that fires after a RequireApproval already
/// queued should short-circuit it, same "Deny short-circuits" pattern
/// senti_core::policies::evaluate's own doc comment already
/// establishes for jurisdiction rules).
pub fn outranks(a: DecisionKind, b: DecisionKind) -> bool {
    profile_for(a).severity > profile_for(b).severity
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deny_outranks_everything_else() {
        assert!(outranks(DecisionKind::Deny, DecisionKind::RequireApproval));
        assert!(outranks(DecisionKind::Deny, DecisionKind::RequireStepUp));
        assert!(outranks(DecisionKind::Deny, DecisionKind::Allow));
    }

    #[test]
    fn allow_outranks_nothing() {
        assert!(!outranks(DecisionKind::Allow, DecisionKind::RequireStepUp));
    }

    #[test]
    fn every_decision_kind_has_a_registered_profile() {
        for kind in [DecisionKind::Allow, DecisionKind::Deny, DecisionKind::RequireApproval, DecisionKind::RequireStepUp] {
            let _ = profile_for(kind);
        }
    }

    #[test]
    fn severity_ordering_is_deterministic() {
        assert!(Severity::Critical > Severity::High);
        assert!(Severity::High > Severity::Medium);
        assert!(Severity::Medium > Severity::Low);
        assert!(Severity::Low > Severity::Informational);
    }
}
