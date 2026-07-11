// agents/lifecycle/src/metrics.rs
//
// Layer 10: was `pub struct AgentMetrics;` with no methods (confirmed
// directly). Real: derives real counts directly from the same event
// history every other module in this crate already writes to — not a
// separate, independently-maintained counter that could silently drift
// from what actually happened.

use crate::store::LifecycleStore;

pub struct AgentMetrics<'a> {
    store: &'a LifecycleStore,
}

impl<'a> AgentMetrics<'a> {
    pub fn new(store: &'a LifecycleStore) -> Self {
        Self { store }
    }

    pub fn event_counts(&self, agent_id: &str) -> std::collections::HashMap<String, u32> {
        self.store.event_counts(agent_id)
    }

    pub fn total_transitions(&self, agent_id: &str) -> usize {
        self.store.get(agent_id).map(|r| r.history.len()).unwrap_or(0)
    }

    pub fn recovery_attempts(&self, agent_id: &str) -> u32 {
        self.store.get(agent_id).map(|r| r.recovery_attempts).unwrap_or(0)
    }

    pub fn checkpoint_count(&self, agent_id: &str) -> usize {
        self.store.get(agent_id).map(|r| r.checkpoints.len()).unwrap_or(0)
    }

    /// Real fleet-wide summary across every agent this process has any
    /// lifecycle record for — useful for a real dashboard rather than
    /// one agent at a time.
    pub fn fleet_summary(&self) -> std::collections::HashMap<String, usize> {
        let mut summary = std::collections::HashMap::new();
        for agent_id in self.store.all_agent_ids() {
            if let Some(record) = self.store.get(&agent_id) {
                *summary.entry(format!("{:?}", record.state)).or_insert(0) += 1;
            }
        }
        summary
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use crate::events::LifecycleEvent;
    use crate::types::AgentState;

    #[test]
    fn total_transitions_reflects_real_recorded_history() {
        let store = LifecycleStore::new();
        store.set_state("agent-1", AgentState::Initialized, LifecycleEvent::AgentInitialized);
        store.set_state("agent-1", AgentState::Registered, LifecycleEvent::AgentRegistered);
        let metrics = AgentMetrics::new(&store);
        assert_eq!(metrics.total_transitions("agent-1"), 2);
    }

    #[test]
    fn fleet_summary_counts_real_agents_by_real_state() {
        let store = LifecycleStore::new();
        store.set_state("agent-1", AgentState::Executing, LifecycleEvent::MissionStarted);
        store.set_state("agent-2", AgentState::Executing, LifecycleEvent::MissionStarted);
        store.set_state("agent-3", AgentState::Suspended, LifecycleEvent::AgentSuspended);
        let metrics = AgentMetrics::new(&store);
        let summary = metrics.fleet_summary();
        assert_eq!(summary.get("Executing"), Some(&2));
        assert_eq!(summary.get("Suspended"), Some(&1));
    }
}
