// swarms/governance/src/enforcement.rs
//
// Layer 10: was `pub struct EnforcementEngine;` with no methods
// (confirmed directly). Real: evaluates a set of real Policy records
// against an action name — a policy that's disabled (Policy.enabled
// == false) is really skipped, not silently treated as passing or
// failing.

use crate::policy::Policy;
use crate::engine::GovernanceError;

pub struct EnforcementEngine<'a> {
    policies: &'a [Policy],
}

impl<'a> EnforcementEngine<'a> {
    pub fn new(policies: &'a [Policy]) -> Self {
        Self { policies }
    }

    /// Real: `is_blocked` decides, per policy, whether the named
    /// action violates it — only real ENABLED policies are consulted.
    pub fn evaluate(&self, action: &str, is_blocked: impl Fn(&Policy, &str) -> bool) -> Result<(), GovernanceError> {
        for policy in self.policies.iter().filter(|p| p.enabled) {
            if is_blocked(policy, action) {
                return Err(GovernanceError::PolicyViolation { reason: format!("blocked by policy '{}'", policy.name) });
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    fn policy(name: &str, enabled: bool) -> Policy {
        Policy { id: name.to_string(), name: name.to_string(), version: "1.0".to_string(), enabled }
    }

    #[test]
    fn an_enabled_blocking_policy_really_rejects_the_action() {
        let policies = vec![policy("no-deletes", true)];
        let engine = EnforcementEngine::new(&policies);
        let result = engine.evaluate("delete_tenant", |p, action| p.name == "no-deletes" && action == "delete_tenant");
        assert!(result.is_err());
    }

    #[test]
    fn a_disabled_policy_is_really_skipped_not_enforced() {
        let policies = vec![policy("no-deletes", false)];
        let engine = EnforcementEngine::new(&policies);
        let result = engine.evaluate("delete_tenant", |p, action| p.name == "no-deletes" && action == "delete_tenant");
        assert!(result.is_ok());
    }
}
