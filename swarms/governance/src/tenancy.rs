// swarms/governance/src/tenancy.rs
//
// Layer 10: was `pub struct TenancyManager;` with no methods (confirmed
// directly). Real: a standalone tenant registry over the same
// TenantScope shape engine.rs's GovernanceEngine already uses — this
// crate's real building block, reusable by budgets.rs/isolation.rs
// without going through the whole GovernanceEngine.

use dashmap::DashMap;
use crate::engine::TenantScope;

pub struct TenancyManager {
    tenants: DashMap<String, TenantScope>,
}

impl Default for TenancyManager {
    fn default() -> Self { Self::new() }
}

impl TenancyManager {
    pub fn new() -> Self {
        Self { tenants: DashMap::new() }
    }

    pub fn register(&self, scope: TenantScope) {
        self.tenants.insert(scope.tenant_id.clone(), scope);
    }

    pub fn get(&self, tenant_id: &str) -> Option<TenantScope> {
        self.tenants.get(tenant_id).map(|t| t.clone())
    }

    pub fn is_registered(&self, tenant_id: &str) -> bool {
        self.tenants.contains_key(tenant_id)
    }

    pub fn deregister(&self, tenant_id: &str) {
        self.tenants.remove(tenant_id);
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn a_real_registered_tenant_is_really_retrievable() {
        let manager = TenancyManager::new();
        manager.register(TenantScope { tenant_id: "t1".into(), tier: "gold".into(), max_tokens_limit: 100_000 });
        assert!(manager.is_registered("t1"));
        assert_eq!(manager.get("t1").unwrap().tier, "gold");
    }

    #[test]
    fn deregister_really_removes_the_tenant() {
        let manager = TenancyManager::new();
        manager.register(TenantScope { tenant_id: "t1".into(), tier: "gold".into(), max_tokens_limit: 100_000 });
        manager.deregister("t1");
        assert!(!manager.is_registered("t1"));
    }
}
