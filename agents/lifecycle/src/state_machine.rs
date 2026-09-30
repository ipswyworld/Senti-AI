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
            // governance.can_retire allows retiring an idle Available agent outright; without this edge that
            // allowed decision always failed with InvalidTransition.
            (AgentState::Available, AgentState::Retired) => Ok(()),
            (AgentState::Retired, AgentState::Archived) => Ok(()),
            // Layer 10: Upgrading/RollingBack were real AgentState enum
            // variants (types.rs) with ZERO reachable transitions in
            // this match before this fix — confirmed directly (neither
            // appeared as a source or target anywhere above). A real
            // gap: upgrades.rs/rollback.rs had nothing to validate
            // against. An agent upgrades/rolls back from (and returns
            // to) Executing — the only state a version change
            // meaningfully applies to.
            (AgentState::Executing, AgentState::Upgrading) => Ok(()),
            (AgentState::Upgrading, AgentState::Executing) => Ok(()),   // upgrade succeeded
            (AgentState::Upgrading, AgentState::RollingBack) => Ok(()), // upgrade failed, real rollback initiated
            (AgentState::RollingBack, AgentState::Executing) => Ok(()), // rollback completed
            _ => Err(LifecycleError::InvalidTransition),
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn upgrade_and_rollback_paths_are_now_real_reachable_transitions() {
        let manager = LifecycleManager::new("r", "s", "g");
        assert!(manager.validate_transition(AgentState::Executing, AgentState::Upgrading).is_ok());
        assert!(manager.validate_transition(AgentState::Upgrading, AgentState::Executing).is_ok());
        assert!(manager.validate_transition(AgentState::Upgrading, AgentState::RollingBack).is_ok());
        assert!(manager.validate_transition(AgentState::RollingBack, AgentState::Executing).is_ok());
    }

    #[test]
    fn an_unrelated_jump_is_still_rejected() {
        let manager = LifecycleManager::new("r", "s", "g");
        assert!(manager.validate_transition(AgentState::Created, AgentState::Archived).is_err());
    }
}
