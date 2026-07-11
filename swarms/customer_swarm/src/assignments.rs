// swarms/customer_swarm/src/assignments.rs
//
// Layer 10: was `pub struct CustomerSwarmAssignments;` with no methods
// (confirmed directly). Real: a queryable record of which real agent
// keys were assigned to which real mission — distinct from
// registry.rs's live CustomerSwarmInstance (that's torn down on
// mission completion; this ledger persists after teardown for audit/
// history purposes, matching events.rs's real AgentsAssigned event).

use dashmap::DashMap;
use uuid::Uuid;

pub struct CustomerSwarmAssignments {
    assignments: DashMap<Uuid, Vec<String>>,
}

impl Default for CustomerSwarmAssignments {
    fn default() -> Self { Self::new() }
}

impl CustomerSwarmAssignments {
    pub fn new() -> Self {
        Self { assignments: DashMap::new() }
    }

    pub fn record(&self, mission_id: Uuid, agent_keys: Vec<String>) {
        self.assignments.insert(mission_id, agent_keys);
    }

    pub fn for_mission(&self, mission_id: Uuid) -> Vec<String> {
        self.assignments.get(&mission_id).map(|v| v.clone()).unwrap_or_default()
    }

    pub fn was_assigned(&self, mission_id: Uuid, agent_key: &str) -> bool {
        self.assignments.get(&mission_id).map(|v| v.contains(&agent_key.to_string())).unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn recorded_assignments_are_really_queryable() {
        let assignments = CustomerSwarmAssignments::new();
        let mission_id = Uuid::new_v4();
        assignments.record(mission_id, vec!["tax.vat".to_string(), "accounting.payroll".to_string()]);
        assert!(assignments.was_assigned(mission_id, "tax.vat"));
        assert!(!assignments.was_assigned(mission_id, "tax.paye"));
        assert_eq!(assignments.for_mission(mission_id).len(), 2);
    }
}
