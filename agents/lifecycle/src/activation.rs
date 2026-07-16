// agents/lifecycle/src/activation.rs
//
// Layer 10: was `pub struct AgentActivator;` with no methods
// (confirmed directly). Real: Validated -> Available -> Assigned, the
// two real transitions state_machine.rs's LifecycleManager already
// enforces but nothing ever drove.

use crate::state_machine::LifecycleManager;
use crate::store::LifecycleStore;
use crate::types::AgentState;
use crate::events::LifecycleEvent;
use crate::errors::LifecycleError;

pub struct AgentActivator<'a> {
    manager: &'a LifecycleManager,
    store:   &'a LifecycleStore,
}

impl<'a> AgentActivator<'a> {
    pub fn new(manager: &'a LifecycleManager, store: &'a LifecycleStore) -> Self {
        Self { manager, store }
    }

    /// Real: makes a Validated agent Available for assignment.
    pub fn make_available(&self, agent_id: &str) -> Result<(), LifecycleError> {
        let current = self.store.get_or_create(agent_id).state;
        self.manager.validate_transition(current, AgentState::Available)?;
        self.store.set_state(agent_id, AgentState::Available, LifecycleEvent::AgentActivated);
        Ok(())
    }

    /// Real: assigns an Available agent to a mission — records which
    /// mission via the event log (the mission_id itself lives on the
    /// AgentTask the caller passes to BaseAgent::execute, not
    /// duplicated here).
    pub fn assign(&self, agent_id: &str) -> Result<(), LifecycleError> {
        let current = self.store.get_or_create(agent_id).state;
        self.manager.validate_transition(current, AgentState::Assigned)?;
        self.store.set_state(agent_id, AgentState::Assigned, LifecycleEvent::AgentAssigned);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn make_available_then_assign_follows_the_real_state_machine() {
        let manager = LifecycleManager::new("r", "s", "g");
        let store = LifecycleStore::new();
        store.set_state("agent-1", AgentState::Validated, LifecycleEvent::AgentValidated);
        let activator = AgentActivator::new(&manager, &store);
        activator.make_available("agent-1").unwrap();
        assert_eq!(store.get("agent-1").unwrap().state, AgentState::Available);
        activator.assign("agent-1").unwrap();
        assert_eq!(store.get("agent-1").unwrap().state, AgentState::Assigned);
    }

    #[test]
    fn assigning_a_non_available_agent_is_rejected_by_the_real_state_machine() {
        let manager = LifecycleManager::new("r", "s", "g");
        let store = LifecycleStore::new();
        // still Created — never went through make_available
        let activator = AgentActivator::new(&manager, &store);
        assert!(activator.assign("agent-1").is_err());
    }
}
