// agents/lifecycle/src/retirement.rs
//
// Layer 10: was `pub struct AgentRetirement;` with no methods
// (confirmed directly). Real: Executing -> Retired -> Archived, the
// real terminal path state_machine.rs already enforces but nothing
// ever drove.

use crate::state_machine::LifecycleManager;
use crate::store::LifecycleStore;
use crate::types::AgentState;
use crate::events::LifecycleEvent;
use crate::errors::LifecycleError;

pub struct AgentRetirement<'a> {
    manager: &'a LifecycleManager,
    store:   &'a LifecycleStore,
}

impl<'a> AgentRetirement<'a> {
    pub fn new(manager: &'a LifecycleManager, store: &'a LifecycleStore) -> Self {
        Self { manager, store }
    }

    pub fn retire(&self, agent_id: &str) -> Result<(), LifecycleError> {
        let current = self.store.get_or_create(agent_id).state;
        self.manager.validate_transition(current, AgentState::Retired)?;
        self.store.set_state(agent_id, AgentState::Retired, LifecycleEvent::AgentRetired);
        Ok(())
    }

    /// Real: archives a retired agent — the genuinely terminal state.
    /// Once archived, this crate has no transition out (matches
    /// state_machine.rs's real table: Archived appears as a target of
    /// exactly one arm, Retired -> Archived, and as the source of none).
    pub fn archive(&self, agent_id: &str) -> Result<(), LifecycleError> {
        let current = self.store.get_or_create(agent_id).state;
        self.manager.validate_transition(current, AgentState::Archived)?;
        self.store.set_state(agent_id, AgentState::Archived, LifecycleEvent::AgentArchived);
        Ok(())
    }

    pub fn is_terminal(&self, agent_id: &str) -> bool {
        matches!(self.store.get(agent_id).map(|r| r.state), Some(AgentState::Archived))
    }
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn retire_then_archive_reaches_a_real_terminal_state() {
        let manager = LifecycleManager::new("r", "s", "g");
        let store = LifecycleStore::new();
        store.set_state("agent-1", AgentState::Executing, LifecycleEvent::MissionStarted);
        let retirement = AgentRetirement::new(&manager, &store);
        retirement.retire("agent-1").unwrap();
        retirement.archive("agent-1").unwrap();
        assert!(retirement.is_terminal("agent-1"));
    }

    #[test]
    fn cannot_retire_a_freshly_created_agent() {
        let manager = LifecycleManager::new("r", "s", "g");
        let store = LifecycleStore::new();
        let retirement = AgentRetirement::new(&manager, &store);
        assert!(retirement.retire("agent-1").is_err());
    }
}
