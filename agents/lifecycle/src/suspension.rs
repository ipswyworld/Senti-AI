// agents/lifecycle/src/suspension.rs
//
// Layer 10: was `pub struct AgentSuspender;` with no methods
// (confirmed directly). Real: Executing -> Suspended, with a real
// reason recorded (not just a state flip) — a caller reviewing why an
// agent is suspended needs that reason, not just the fact of it.

use crate::state_machine::LifecycleManager;
use crate::store::LifecycleStore;
use crate::types::AgentState;
use crate::events::LifecycleEvent;
use crate::errors::LifecycleError;

pub struct AgentSuspender<'a> {
    manager: &'a LifecycleManager,
    store:   &'a LifecycleStore,
}

impl<'a> AgentSuspender<'a> {
    pub fn new(manager: &'a LifecycleManager, store: &'a LifecycleStore) -> Self {
        Self { manager, store }
    }

    pub fn suspend(&self, agent_id: &str, reason: &str) -> Result<(), LifecycleError> {
        let current = self.store.get_or_create(agent_id).state;
        self.manager.validate_transition(current, AgentState::Suspended)?;
        self.store.set_state(agent_id, AgentState::Suspended, LifecycleEvent::AgentSuspended);
        self.store.set_suspension_reason(agent_id, Some(reason.to_string()));
        Ok(())
    }

    pub fn suspension_reason(&self, agent_id: &str) -> Option<String> {
        self.store.get(agent_id)?.suspension_reason
    }
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn suspend_records_a_real_reason_not_just_a_state_flip() {
        let manager = LifecycleManager::new("r", "s", "g");
        let store = LifecycleStore::new();
        store.set_state("agent-1", AgentState::Executing, LifecycleEvent::MissionStarted);
        let suspender = AgentSuspender::new(&manager, &store);
        suspender.suspend("agent-1", "downstream tool circuit breaker open").unwrap();
        assert_eq!(store.get("agent-1").unwrap().state, AgentState::Suspended);
        assert_eq!(suspender.suspension_reason("agent-1").unwrap(), "downstream tool circuit breaker open");
    }
}
