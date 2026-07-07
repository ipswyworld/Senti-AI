// agents/lifecycle/src/state_machine.rs
// LifecycleManager structure definition

use crate::types::AgentState;
use crate::errors::LifecycleError;

pub struct LifecycleManager {
    pub registry:   String,
    pub supervisor: String,
    pub governance: String,
}

impl LifecycleManager {
    pub fn new(registry: &str, supervisor: &str, governance: &str) -> Self {
        Self {
            registry:   registry.to_string(),
            supervisor: supervisor.to_string(),
            governance: governance.to_string(),
        }
    }

    pub fn validate_transition(&self, current: AgentState, target: AgentState) -> Result<(), LifecycleError> {
        // Enforce valid state transitions
        match (current, target) {
            (AgentState::Created, AgentState::Initialized) => Ok(()),
            (AgentState::Initialized, AgentState::Registered) => Ok(()),
            (AgentState::Registered, AgentState::Validated) => Ok(()),
            (AgentState::Validated, AgentState::Available) => Ok(()),
            (AgentState::Available, AgentState::Assigned) => Ok(()),
            (AgentState::Assigned, AgentState::Executing) => Ok(()),
            (AgentState::Executing, AgentState::Suspended) => Ok(()),
            (AgentState::Suspended, AgentState::Recovering) => Ok(()),
            (AgentState::Recovering, AgentState::Executing) => Ok(()),
            (AgentState::Executing, AgentState::Retired) => Ok(()),
            (AgentState::Retired, AgentState::Archived) => Ok(()),
            _ => Err(LifecycleError::InvalidTransition),
        }
    }
}
