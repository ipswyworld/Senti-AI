// swarms/governance/src/quotas.rs
//
// Layer 10: was `pub struct QuotaEngine;` with no methods (confirmed
// directly). Real, distinct from budgets.rs: a real per-tenant
// operation-count quota within a fixed window (not token volume — a
// tenant might be well within its token budget but still be
// hammering the swarm with request count).

use dashmap::DashMap;
use crate::engine::GovernanceError;

#[derive(Debug, Clone)]
struct QuotaState {
    limit: u32,
    used:  u32,
}

pub struct QuotaEngine {
    quotas: DashMap<String, QuotaState>,
}

impl Default for QuotaEngine {
    fn default() -> Self { Self::new() }
}

impl QuotaEngine {
    pub fn new() -> Self {
        Self { quotas: DashMap::new() }
    }

    pub fn set_quota(&self, tenant_id: &str, limit: u32) {
        self.quotas.insert(tenant_id.to_string(), QuotaState { limit, used: 0 });
    }

    pub fn try_use(&self, tenant_id: &str) -> Result<(), GovernanceError> {
        let mut entry = self.quotas.entry(tenant_id.to_string()).or_insert(QuotaState { limit: u32::MAX, used: 0 });
        if entry.used >= entry.limit {
            return Err(GovernanceError::Unauthorized { reason: "quota exceeded".to_string() });
        }
        entry.used += 1;
        Ok(())
    }

    pub fn reset(&self, tenant_id: &str) {
        if let Some(mut entry) = self.quotas.get_mut(tenant_id) {
            entry.used = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn quota_is_really_enforced_and_resettable() {
        let engine = QuotaEngine::new();
        engine.set_quota("t1", 2);
        engine.try_use("t1").unwrap();
        engine.try_use("t1").unwrap();
        assert!(engine.try_use("t1").is_err());
        engine.reset("t1");
        assert!(engine.try_use("t1").is_ok());
    }
}
