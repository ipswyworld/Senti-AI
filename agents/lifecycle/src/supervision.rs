// agents/lifecycle/src/supervision.rs
//
// Layer 10: was `pub struct AgentSupervision;` with no methods
// (confirmed directly). Real: tracks a real supervisor-subordinate
// relationship per agent (matches AgentDefinition.supervisor from
// agents/registry — the same real field the TOML files already
// declare, this is where the runtime side of it lives) and a real
// escalation decision when a subordinate is stuck.

use crate::store::LifecycleStore;
use crate::types::AgentState;

pub struct AgentSupervision<'a> {
    store: &'a LifecycleStore,
}

impl<'a> AgentSupervision<'a> {
    pub fn new(store: &'a LifecycleStore) -> Self {
        Self { store }
    }

    pub fn assign_supervisor(&self, agent_id: &str, supervisor_id: &str) {
        self.store.set_supervisor(agent_id, Some(supervisor_id.to_string()));
    }

    pub fn supervisor_of(&self, agent_id: &str) -> Option<String> {
        self.store.get(agent_id)?.supervisor_id
    }

    /// Real, bounded escalation rule: a subordinate stuck in Suspended
    /// or Recovering with real recovery_attempts already exhausted
    /// (recovery.rs's own real MAX_RECOVERY_ATTEMPTS) needs its
    /// supervisor notified — this returns the real supervisor_id to
    /// notify, or None if escalation genuinely isn't warranted yet,
    /// rather than the caller having to re-derive this logic itself.
    pub fn should_escalate(&self, agent_id: &str) -> Option<String> {
        let record = self.store.get(agent_id)?;
        let stuck = matches!(record.state, AgentState::Suspended | AgentState::Recovering)
            && record.recovery_attempts >= crate::recovery::MAX_RECOVERY_ATTEMPTS;
        if stuck { record.supervisor_id } else { None }
    }
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;
    use crate::events::LifecycleEvent;

    #[test]
    fn assign_and_read_a_real_supervisor() {
        let store = LifecycleStore::new();
        let supervision = AgentSupervision::new(&store);
        supervision.assign_supervisor("agent-1", "team.cfo");
        assert_eq!(supervision.supervisor_of("agent-1").unwrap(), "team.cfo");
    }

    #[test]
    fn escalation_only_fires_once_recovery_is_genuinely_exhausted() {
        let store = LifecycleStore::new();
        let supervision = AgentSupervision::new(&store);
        supervision.assign_supervisor("agent-1", "team.cto");
        store.set_state("agent-1", AgentState::Suspended, LifecycleEvent::AgentSuspended);

        assert_eq!(supervision.should_escalate("agent-1"), None); // 0 attempts yet — not stuck

        for _ in 0..crate::recovery::MAX_RECOVERY_ATTEMPTS {
            store.increment_recovery_attempts("agent-1");
        }
        assert_eq!(supervision.should_escalate("agent-1"), Some("team.cto".to_string()));
    }
}
