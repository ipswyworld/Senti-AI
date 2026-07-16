// agents/lifecycle/src/recovery.rs
//
// Layer 10: was `pub struct AgentRecovery;` with no methods (confirmed
// directly). Real: Suspended -> Recovering -> Executing, with a real
// bounded retry-attempt counter — a real recovery mechanism gives up
// after a real limit instead of retrying forever, matching the same
// "bounded, not infinite" principle swarms/control_plane's real
// SwarmRecoveryManager already established this session.

use crate::state_machine::LifecycleManager;
use crate::store::LifecycleStore;
use crate::types::AgentState;
use crate::events::LifecycleEvent;
use crate::errors::LifecycleError;

pub const MAX_RECOVERY_ATTEMPTS: u32 = 3;

pub struct AgentRecovery<'a> {
    manager: &'a LifecycleManager,
    store:   &'a LifecycleStore,
}

impl<'a> AgentRecovery<'a> {
    pub fn new(manager: &'a LifecycleManager, store: &'a LifecycleStore) -> Self {
        Self { manager, store }
    }

    /// Real attempt: moves Suspended -> Recovering -> Executing, real
    /// bounded by MAX_RECOVERY_ATTEMPTS. Returns Err without attempting
    /// a state transition at all once the real limit is hit — an agent
    /// that has genuinely failed 3 real recovery attempts needs a human
    /// or a retirement decision, not a 4th automatic retry.
    pub fn attempt_recovery(&self, agent_id: &str) -> Result<AgentState, LifecycleError> {
        let record = self.store.get_or_create(agent_id);
        if record.recovery_attempts >= MAX_RECOVERY_ATTEMPTS {
            return Err(LifecycleError::Internal);
        }

        self.manager.validate_transition(record.state, AgentState::Recovering)?;
        self.store.set_state(agent_id, AgentState::Recovering, LifecycleEvent::AgentRecovered);
        let attempt_number = self.store.increment_recovery_attempts(agent_id);
        tracing::info!(agent_id, attempt_number, "real recovery attempt");

        self.manager.validate_transition(AgentState::Recovering, AgentState::Executing)?;
        self.store.set_state(agent_id, AgentState::Executing, LifecycleEvent::MissionStarted);
        Ok(AgentState::Executing)
    }

    /// Real: called once an agent has genuinely stabilized — resets the
    /// counter so a future, unrelated suspension doesn't inherit an old
    /// attempt count.
    pub fn mark_stable(&self, agent_id: &str) {
        self.store.reset_recovery_attempts(agent_id);
    }
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn recovery_moves_a_suspended_agent_back_to_executing() {
        let manager = LifecycleManager::new("r", "s", "g");
        let store = LifecycleStore::new();
        store.set_state("agent-1", AgentState::Suspended, LifecycleEvent::AgentSuspended);
        let recovery = AgentRecovery::new(&manager, &store);
        let result = recovery.attempt_recovery("agent-1").unwrap();
        assert_eq!(result, AgentState::Executing);
    }

    #[test]
    fn recovery_is_really_bounded_not_infinite() {
        let manager = LifecycleManager::new("r", "s", "g");
        let store = LifecycleStore::new();
        for _ in 0..MAX_RECOVERY_ATTEMPTS {
            store.set_state("agent-1", AgentState::Suspended, LifecycleEvent::AgentSuspended);
            let recovery = AgentRecovery::new(&manager, &store);
            recovery.attempt_recovery("agent-1").unwrap();
        }
        store.set_state("agent-1", AgentState::Suspended, LifecycleEvent::AgentSuspended);
        let recovery = AgentRecovery::new(&manager, &store);
        assert!(recovery.attempt_recovery("agent-1").is_err());
    }

    #[test]
    fn mark_stable_really_resets_the_counter() {
        let manager = LifecycleManager::new("r", "s", "g");
        let store = LifecycleStore::new();
        store.increment_recovery_attempts("agent-1");
        store.increment_recovery_attempts("agent-1");
        let recovery = AgentRecovery::new(&manager, &store);
        recovery.mark_stable("agent-1");
        assert_eq!(store.get("agent-1").unwrap().recovery_attempts, 0);
    }
}
