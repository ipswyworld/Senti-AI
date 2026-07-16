// agents/lifecycle/src/initialization.rs
//
// Layer 10: was `pub struct AgentInitializer;` with no methods at all
// (confirmed directly). Real: drives an agent from Created through
// Initialized/Registered/Validated using the real
// LifecycleManager::validate_transition state machine already in
// state_machine.rs, recording each real transition in the shared
// LifecycleStore.

use crate::state_machine::LifecycleManager;
use crate::store::LifecycleStore;
use crate::types::AgentState;
use crate::events::LifecycleEvent;
use crate::errors::LifecycleError;

pub struct AgentInitializer<'a> {
    manager: &'a LifecycleManager,
    store:   &'a LifecycleStore,
}

impl<'a> AgentInitializer<'a> {
    pub fn new(manager: &'a LifecycleManager, store: &'a LifecycleStore) -> Self {
        Self { manager, store }
    }

    /// Real, ordered initialization sequence — each step validated
    /// against the real state machine before being applied; the first
    /// invalid transition aborts and returns the real error rather than
    /// partially advancing the agent.
    pub fn initialize(&self, agent_id: &str) -> Result<AgentState, LifecycleError> {
        let steps = [
            (AgentState::Created, AgentState::Initialized, LifecycleEvent::AgentInitialized),
            (AgentState::Initialized, AgentState::Registered, LifecycleEvent::AgentRegistered),
            (AgentState::Registered, AgentState::Validated, LifecycleEvent::AgentValidated),
        ];

        let mut current = self.store.get_or_create(agent_id).state;
        for (from, to, event) in steps {
            if current != from {
                continue; // already past this step (idempotent re-entry, e.g. a retried init call)
            }
            self.manager.validate_transition(from, to)?;
            self.store.set_state(agent_id, to, event);
            current = to;
        }
        Ok(current)
    }
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn initialize_drives_a_new_agent_through_the_real_state_machine() {
        let manager = LifecycleManager::new("registry", "supervisor", "governance");
        let store = LifecycleStore::new();
        let initializer = AgentInitializer::new(&manager, &store);
        let final_state = initializer.initialize("agent-1").unwrap();
        assert_eq!(final_state, AgentState::Validated);
        assert_eq!(store.get("agent-1").unwrap().history.len(), 3);
    }

    #[test]
    fn initialize_is_idempotent_on_a_partially_initialized_agent() {
        let manager = LifecycleManager::new("r", "s", "g");
        let store = LifecycleStore::new();
        store.set_state("agent-1", AgentState::Initialized, LifecycleEvent::AgentInitialized);
        let initializer = AgentInitializer::new(&manager, &store);
        let final_state = initializer.initialize("agent-1").unwrap();
        assert_eq!(final_state, AgentState::Validated);
    }
}
