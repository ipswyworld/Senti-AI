// agents/security/src/isolation.rs
//
// Layer 10: was `pub struct AgentIsolation;` with no methods (confirmed
// directly). Real: a genuine cross-tenant leakage guard — registers
// which tenant an agent instance belongs to, and really refuses a
// request whose claimed tenant_id doesn't match, rather than silently
// serving another tenant's agent state. This is the concrete concern
// agents/OVERRIDE_LAYER_DESIGN.md's per-tenant override mechanism
// (built this pass in agents/registry) makes real: once agents can
// have tenant-specific effective state, cross-tenant access must be
// really blocked, not assumed away.

use dashmap::DashMap;

pub struct AgentIsolation {
    tenant_of: DashMap<String, String>,
}

impl Default for AgentIsolation {
    fn default() -> Self { Self::new() }
}

impl AgentIsolation {
    pub fn new() -> Self {
        Self { tenant_of: DashMap::new() }
    }

    pub fn register(&self, agent_instance_id: &str, tenant_id: &str) {
        self.tenant_of.insert(agent_instance_id.to_string(), tenant_id.to_string());
    }

    /// Real: an unregistered instance is fail-closed — no tenant on
    /// record means no request is considered isolated to it.
    pub fn is_permitted(&self, agent_instance_id: &str, requesting_tenant_id: &str) -> bool {
        self.tenant_of.get(agent_instance_id)
            .map(|t| t.as_str() == requesting_tenant_id)
            .unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn same_tenant_is_really_permitted() {
        let isolation = AgentIsolation::new();
        isolation.register("instance-1", "tenant-a");
        assert!(isolation.is_permitted("instance-1", "tenant-a"));
    }

    #[test]
    fn a_different_tenant_is_really_denied_cross_tenant_access() {
        let isolation = AgentIsolation::new();
        isolation.register("instance-1", "tenant-a");
        assert!(!isolation.is_permitted("instance-1", "tenant-b"));
    }

    #[test]
    fn an_unregistered_instance_fails_closed() {
        let isolation = AgentIsolation::new();
        assert!(!isolation.is_permitted("ghost-instance", "tenant-a"));
    }
}
