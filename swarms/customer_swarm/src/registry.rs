// swarms/customer_swarm/src/registry.rs
//
// Layer 10: was `pub struct CustomerSwarmRegistry;` with no methods
// (confirmed directly). Real: tracks real live CustomerSwarmInstances
// by mission_id — builder.rs's spawn_for_mission produces an instance
// but had nowhere real to be looked up from afterward; without this,
// only the immediate caller of spawn_for_mission could ever reach a
// live instance again.

use dashmap::DashMap;
use uuid::Uuid;
use crate::builder::CustomerSwarmInstance;

pub struct CustomerSwarmRegistry {
    instances: DashMap<Uuid, CustomerSwarmInstance>,
}

impl Default for CustomerSwarmRegistry {
    fn default() -> Self { Self::new() }
}

impl CustomerSwarmRegistry {
    pub fn new() -> Self {
        Self { instances: DashMap::new() }
    }

    pub fn register(&self, instance: CustomerSwarmInstance) {
        self.instances.insert(instance.mission_id, instance);
    }

    /// Real: removes and returns the real instance (ownership moves
    /// out) so the caller can really tear it down via
    /// builder::CustomerSwarmBuilder::teardown — a registered instance
    /// isn't Clone (it owns live agent Mutexes), so lookup-without-
    /// removal isn't offered here; `is_active` below covers the
    /// read-only case.
    pub fn take(&self, mission_id: Uuid) -> Option<CustomerSwarmInstance> {
        self.instances.remove(&mission_id).map(|(_, v)| v)
    }

    pub fn is_active(&self, mission_id: Uuid) -> bool {
        self.instances.contains_key(&mission_id)
    }

    pub fn active_count(&self) -> usize {
        self.instances.len()
    }

    pub fn agent_count(&self, mission_id: Uuid) -> Option<usize> {
        self.instances.get(&mission_id).map(|i| i.agents.len())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use dashmap::DashMap as AgentsMap;

    fn empty_instance() -> CustomerSwarmInstance {
        CustomerSwarmInstance { mission_id: Uuid::new_v4(), tenant_id: "t1".to_string(), agents: AgentsMap::new() }
    }

    #[test]
    fn register_then_is_active_reflects_real_state() {
        let registry = CustomerSwarmRegistry::new();
        let instance = empty_instance();
        let id = instance.mission_id;
        registry.register(instance);
        assert!(registry.is_active(id));
        assert_eq!(registry.active_count(), 1);
    }

    #[test]
    fn take_really_removes_the_instance_from_the_registry() {
        let registry = CustomerSwarmRegistry::new();
        let instance = empty_instance();
        let id = instance.mission_id;
        registry.register(instance);
        assert!(registry.take(id).is_some());
        assert!(!registry.is_active(id));
    }
}
