// agents/security/src/policies.rs
//
// Layer 10: was `pub struct SecurityPolicies;` with no methods
// (confirmed directly). Real, narrow decision: given a real threat
// score and real quarantine state (both from store.rs), should this
// agent be allowed to execute right now — the single composed gate
// core/api's invocation path can call before dispatching to
// agents/base::run_agent_turn.

use crate::store::SecurityStore;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PolicyDecision {
    Allow,
    DenyQuarantined,
    DenyThreatScoreTooHigh,
    DenyLocked,
}

pub struct SecurityPolicies {
    pub max_threat_score: f64,
}

impl Default for SecurityPolicies {
    fn default() -> Self {
        Self { max_threat_score: 75.0 }
    }
}

impl SecurityPolicies {
    pub fn evaluate(&self, store: &SecurityStore, agent_id: &str) -> PolicyDecision {
        if store.is_locked(agent_id) {
            return PolicyDecision::DenyLocked;
        }
        let record = store.get_or_create(agent_id);
        if record.quarantined {
            return PolicyDecision::DenyQuarantined;
        }
        if record.threat_score >= self.max_threat_score {
            return PolicyDecision::DenyThreatScoreTooHigh;
        }
        PolicyDecision::Allow
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn a_real_clean_agent_is_allowed() {
        let store = SecurityStore::new();
        assert_eq!(SecurityPolicies::default().evaluate(&store, "a1"), PolicyDecision::Allow);
    }

    #[test]
    fn a_really_quarantined_agent_is_denied() {
        let store = SecurityStore::new();
        store.quarantine("a1");
        assert_eq!(SecurityPolicies::default().evaluate(&store, "a1"), PolicyDecision::DenyQuarantined);
    }

    #[test]
    fn a_high_real_threat_score_is_denied() {
        let store = SecurityStore::new();
        store.set_threat_score("a1", 90.0);
        assert_eq!(SecurityPolicies::default().evaluate(&store, "a1"), PolicyDecision::DenyThreatScoreTooHigh);
    }
}
