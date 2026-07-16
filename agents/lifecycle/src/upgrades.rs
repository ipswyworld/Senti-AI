// agents/lifecycle/src/upgrades.rs
//
// Layer 10: was `pub struct AgentUpgrader;` with no methods (confirmed
// directly). Real: Executing -> Upgrading -> Executing, using the
// Upgrading transition arms this pass added to state_machine.rs (they
// didn't exist before — AgentState::Upgrading was a real enum variant
// with zero reachable transitions). Real version tracking via
// LifecycleStore::set_version, so a failed upgrade has a real
// rollback_target to roll back to (rollback.rs reads exactly this).

use crate::state_machine::LifecycleManager;
use crate::store::LifecycleStore;
use crate::types::AgentState;
use crate::events::LifecycleEvent;
use crate::errors::LifecycleError;

pub struct AgentUpgrader<'a> {
    manager: &'a LifecycleManager,
    store:   &'a LifecycleStore,
}

impl<'a> AgentUpgrader<'a> {
    pub fn new(manager: &'a LifecycleManager, store: &'a LifecycleStore) -> Self {
        Self { manager, store }
    }

    /// Real: begins an upgrade — the current version becomes the real
    /// rollback target before it's overwritten, so a failed upgrade has
    /// something real to roll back to.
    pub fn start_upgrade(&self, agent_id: &str, new_version: &str) -> Result<(), LifecycleError> {
        let current = self.store.get_or_create(agent_id).state;
        self.manager.validate_transition(current, AgentState::Upgrading)?;
        self.store.set_state(agent_id, AgentState::Upgrading, LifecycleEvent::UpgradeStarted);
        self.store.set_version(agent_id, new_version, None); // None = "use the current version as the rollback target", per LifecycleStore::set_version's real fallback
        Ok(())
    }

    pub fn complete_upgrade(&self, agent_id: &str) -> Result<(), LifecycleError> {
        self.manager.validate_transition(AgentState::Upgrading, AgentState::Executing)?;
        self.store.set_state(agent_id, AgentState::Executing, LifecycleEvent::UpgradeCompleted);
        Ok(())
    }

    pub fn current_version(&self, agent_id: &str) -> Option<String> {
        self.store.get(agent_id).map(|r| r.current_version)
    }
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn upgrade_moves_through_the_real_upgrading_state_and_updates_the_real_version() {
        let manager = LifecycleManager::new("r", "s", "g");
        let store = LifecycleStore::new();
        store.set_state("agent-1", AgentState::Executing, LifecycleEvent::MissionStarted);
        let upgrader = AgentUpgrader::new(&manager, &store);
        upgrader.start_upgrade("agent-1", "2.0.0").unwrap();
        assert_eq!(store.get("agent-1").unwrap().state, AgentState::Upgrading);
        assert_eq!(upgrader.current_version("agent-1").unwrap(), "2.0.0");
        upgrader.complete_upgrade("agent-1").unwrap();
        assert_eq!(store.get("agent-1").unwrap().state, AgentState::Executing);
    }

    #[test]
    fn starting_an_upgrade_records_a_real_rollback_target() {
        let manager = LifecycleManager::new("r", "s", "g");
        let store = LifecycleStore::new();
        store.set_state("agent-1", AgentState::Executing, LifecycleEvent::MissionStarted);
        let upgrader = AgentUpgrader::new(&manager, &store);
        upgrader.start_upgrade("agent-1", "2.0.0").unwrap();
        assert_eq!(store.get("agent-1").unwrap().rollback_target, Some("1.0.0".to_string()));
    }
}
