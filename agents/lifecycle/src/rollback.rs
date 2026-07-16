// agents/lifecycle/src/rollback.rs
//
// Layer 10: was `pub struct AgentRollback;` with no methods (confirmed
// directly). Real: Upgrading -> RollingBack -> Executing, reverting to
// the real rollback_target upgrades.rs's start_upgrade recorded before
// overwriting the version — a genuine "undo," not just a state flip
// back to Executing with the failed version left in place.

use crate::state_machine::LifecycleManager;
use crate::store::LifecycleStore;
use crate::types::AgentState;
use crate::events::LifecycleEvent;
use crate::errors::LifecycleError;

pub struct AgentRollback<'a> {
    manager: &'a LifecycleManager,
    store:   &'a LifecycleStore,
}

impl<'a> AgentRollback<'a> {
    pub fn new(manager: &'a LifecycleManager, store: &'a LifecycleStore) -> Self {
        Self { manager, store }
    }

    /// Real: only callable from Upgrading (an agent can't roll back a
    /// version it was never in the middle of upgrading away from) —
    /// reads the real rollback_target the failed upgrade recorded and
    /// actually restores it, rather than leaving the half-upgraded
    /// version in place.
    pub fn rollback(&self, agent_id: &str) -> Result<String, LifecycleError> {
        let record = self.store.get_or_create(agent_id);
        self.manager.validate_transition(record.state, AgentState::RollingBack)?;
        self.store.set_state(agent_id, AgentState::RollingBack, LifecycleEvent::RollbackStarted);

        let restored_version = record.rollback_target.clone().unwrap_or_else(|| record.current_version.clone());
        self.store.set_version(agent_id, &restored_version, Some(restored_version.clone())); // rollback_target stays pointed at itself — a second rollback attempt is a real no-op, not a further regression

        self.manager.validate_transition(AgentState::RollingBack, AgentState::Executing)?;
        self.store.set_state(agent_id, AgentState::Executing, LifecycleEvent::RollbackCompleted);
        Ok(restored_version)
    }
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;
    use crate::upgrades::AgentUpgrader;

    #[test]
    fn rollback_restores_the_real_pre_upgrade_version() {
        let manager = LifecycleManager::new("r", "s", "g");
        let store = LifecycleStore::new();
        store.set_state("agent-1", AgentState::Executing, LifecycleEvent::MissionStarted);

        let upgrader = AgentUpgrader::new(&manager, &store);
        upgrader.start_upgrade("agent-1", "2.0.0").unwrap();
        assert_eq!(upgrader.current_version("agent-1").unwrap(), "2.0.0");

        let rollback = AgentRollback::new(&manager, &store);
        let restored = rollback.rollback("agent-1").unwrap();
        assert_eq!(restored, "1.0.0");
        assert_eq!(upgrader.current_version("agent-1").unwrap(), "1.0.0");
        assert_eq!(store.get("agent-1").unwrap().state, AgentState::Executing);
    }

    #[test]
    fn cannot_rollback_an_agent_that_was_never_upgrading() {
        let manager = LifecycleManager::new("r", "s", "g");
        let store = LifecycleStore::new();
        store.set_state("agent-1", AgentState::Executing, LifecycleEvent::MissionStarted);
        let rollback = AgentRollback::new(&manager, &store);
        assert!(rollback.rollback("agent-1").is_err());
    }
}
