// agents/lifecycle/src/validation.rs
//
// Layer 10: was `pub struct AgentValidation;` with no methods
// (confirmed directly). Real: the checks the Registered -> Validated
// transition (state_machine.rs) should actually gate on — before this,
// nothing verified anything, "Validated" just meant "initialization.rs
// happened to reach this state."

use crate::store::LifecycleStore;
use crate::types::AgentState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationFailure {
    pub reason: String,
}

pub struct AgentValidation<'a> {
    store: &'a LifecycleStore,
}

impl<'a> AgentValidation<'a> {
    pub fn new(store: &'a LifecycleStore) -> Self {
        Self { store }
    }

    /// Real checks: an agent can only be validated from Registered (the
    /// real state machine already enforces the transition itself, this
    /// is the *content* check beyond just "was it in the right state") —
    /// and a validated agent must have a real event history proving
    /// initialization actually ran (not an agent record that was
    /// hand-crafted straight into Registered without going through
    /// AgentInitializer at all).
    pub fn validate(&self, agent_id: &str) -> Result<(), ValidationFailure> {
        let Some(record) = self.store.get(agent_id) else {
            return Err(ValidationFailure { reason: format!("agent '{}' has no lifecycle record at all", agent_id) });
        };

        if record.state != AgentState::Registered {
            return Err(ValidationFailure {
                reason: format!("agent '{}' is in state {:?}, not Registered — cannot validate from here", agent_id, record.state),
            });
        }

        if record.history.is_empty() {
            return Err(ValidationFailure {
                reason: format!("agent '{}' reached Registered with zero recorded lifecycle events — did not go through real initialization", agent_id),
            });
        }

        Ok(())
    }

    /// The check to run AFTER `AgentInitializer::initialize`, which already drives the agent through
    /// Registered -> Validated. `validate` only accepts Registered, so `onboard` calling it after
    /// initialization always failed; this confirms the agent really reached Validated, with events to prove it.
    pub fn confirm_validated(&self, agent_id: &str) -> Result<(), ValidationFailure> {
        let Some(record) = self.store.get(agent_id) else {
            return Err(ValidationFailure { reason: format!("agent '{}' has no lifecycle record at all", agent_id) });
        };
        if record.state != AgentState::Validated {
            return Err(ValidationFailure {
                reason: format!("agent '{}' is in state {:?}, not Validated", agent_id, record.state),
            });
        }
        if record.history.is_empty() {
            return Err(ValidationFailure {
                reason: format!("agent '{}' is Validated with zero recorded lifecycle events", agent_id),
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use crate::events::LifecycleEvent;

    #[test]
    fn a_properly_initialized_registered_agent_passes_validation() {
        let store = LifecycleStore::new();
        store.set_state("agent-1", AgentState::Initialized, LifecycleEvent::AgentInitialized);
        store.set_state("agent-1", AgentState::Registered, LifecycleEvent::AgentRegistered);
        let validation = AgentValidation::new(&store);
        assert!(validation.validate("agent-1").is_ok());
    }

    #[test]
    fn an_agent_not_in_registered_fails_validation() {
        let store = LifecycleStore::new();
        store.set_state("agent-1", AgentState::Executing, LifecycleEvent::MissionStarted);
        let validation = AgentValidation::new(&store);
        assert!(validation.validate("agent-1").is_err());
    }

    #[test]
    fn an_unknown_agent_fails_validation_with_a_real_reason() {
        let store = LifecycleStore::new();
        let validation = AgentValidation::new(&store);
        let result = validation.validate("ghost-agent");
        assert!(result.is_err());
        assert!(result.unwrap_err().reason.contains("no lifecycle record"));
    }
}
