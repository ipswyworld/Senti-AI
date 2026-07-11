// swarms/customer_swarm/src/monitoring.rs
//
// Layer 10: was `pub struct CustomerSwarmMonitoring;` with no methods
// (confirmed directly). Real: composes registry.rs's real live-
// instance state with health.rs's real evaluation into a single
// real fleet-level snapshot.

use crate::registry::CustomerSwarmRegistry;
use crate::health::{CustomerSwarmHealth, SwarmHealth};
use uuid::Uuid;

pub struct CustomerSwarmMonitoring<'a> {
    registry: &'a CustomerSwarmRegistry,
}

impl<'a> CustomerSwarmMonitoring<'a> {
    pub fn new(registry: &'a CustomerSwarmRegistry) -> Self {
        Self { registry }
    }

    pub fn health_for(&self, mission_id: Uuid) -> SwarmHealth {
        CustomerSwarmHealth::evaluate(self.registry.agent_count(mission_id))
    }

    pub fn active_missions(&self) -> usize {
        self.registry.active_count()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn health_for_a_real_missing_mission_is_honestly_missing() {
        let registry = CustomerSwarmRegistry::new();
        let monitoring = CustomerSwarmMonitoring::new(&registry);
        assert_eq!(monitoring.health_for(Uuid::new_v4()), SwarmHealth::Missing);
    }
}
