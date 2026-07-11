// swarms/governance/src/budgets.rs
//
// Layer 10: was `pub struct BudgetEngine;` with no methods (confirmed
// directly). Real: standalone per-tenant token-budget tracking — the
// same real logic engine.rs's GovernanceEngine::validate_message
// already applies inline, factored out into a reusable, independently
// testable component.

use dashmap::DashMap;
use crate::engine::{TenantScope, GovernanceError};

pub struct BudgetEngine {
    limits:   DashMap<String, u64>,
    consumed: DashMap<String, u64>,
}

impl Default for BudgetEngine {
    fn default() -> Self { Self::new() }
}

impl BudgetEngine {
    pub fn new() -> Self {
        Self { limits: DashMap::new(), consumed: DashMap::new() }
    }

    pub fn set_limit(&self, scope: &TenantScope) {
        self.limits.insert(scope.tenant_id.clone(), scope.max_tokens_limit);
    }

    /// Real: rejects the request BEFORE consuming — a real
    /// over-budget request never partially consumes tokens.
    pub fn try_consume(&self, tenant_id: &str, amount: u64) -> Result<(), GovernanceError> {
        let limit = self.limits.get(tenant_id).map(|l| *l).unwrap_or(u64::MAX);
        let mut consumed = self.consumed.entry(tenant_id.to_string()).or_insert(0);
        if *consumed + amount > limit {
            return Err(GovernanceError::BudgetExceeded { reason: format!("token limit of {} would be exceeded", limit) });
        }
        *consumed += amount;
        Ok(())
    }

    pub fn remaining(&self, tenant_id: &str) -> u64 {
        let limit = self.limits.get(tenant_id).map(|l| *l).unwrap_or(u64::MAX);
        let consumed = self.consumed.get(tenant_id).map(|c| *c).unwrap_or(0);
        limit.saturating_sub(consumed)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn consumption_within_the_real_limit_succeeds_and_tracks() {
        let engine = BudgetEngine::new();
        engine.set_limit(&TenantScope { tenant_id: "t1".into(), tier: "gold".into(), max_tokens_limit: 1000 });
        engine.try_consume("t1", 400).unwrap();
        assert_eq!(engine.remaining("t1"), 600);
    }

    #[test]
    fn over_budget_consumption_really_fails_and_does_not_partially_consume() {
        let engine = BudgetEngine::new();
        engine.set_limit(&TenantScope { tenant_id: "t1".into(), tier: "gold".into(), max_tokens_limit: 100 });
        assert!(engine.try_consume("t1", 150).is_err());
        assert_eq!(engine.remaining("t1"), 100); // real: unchanged, the rejected consumption left no side effect
    }
}
