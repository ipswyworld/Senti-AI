// agents/lifecycle/src/transitions.rs
//
// Layer 10: was `pub struct StateTransitions;` with no methods
// (confirmed directly). Real: exposes the same transition table
// state_machine.rs's validate_transition enforces, but as queryable
// data ("what states can X move to") rather than only a yes/no check on
// one specific (current, target) pair — useful for a real UI/API that
// wants to show a caller their actual valid next moves.

use crate::state_machine::LifecycleManager;
use crate::types::AgentState;

pub struct StateTransitions<'a> {
    manager: &'a LifecycleManager,
}

const ALL_STATES: &[AgentState] = &[
    AgentState::Created, AgentState::Initialized, AgentState::Registered, AgentState::Validated,
    AgentState::Available, AgentState::Assigned, AgentState::Executing, AgentState::Suspended,
    AgentState::Recovering, AgentState::Upgrading, AgentState::RollingBack, AgentState::Retired,
    AgentState::Archived,
];

impl<'a> StateTransitions<'a> {
    pub fn new(manager: &'a LifecycleManager) -> Self {
        Self { manager }
    }

    /// Real: derived by actually calling validate_transition against
    /// every real AgentState variant — not a second, independently
    /// hand-maintained copy of the transition table that could drift
    /// out of sync with state_machine.rs's real one.
    pub fn valid_next_states(&self, current: AgentState) -> Vec<AgentState> {
        ALL_STATES.iter()
            .copied()
            .filter(|&target| self.manager.validate_transition(current, target).is_ok())
            .collect()
    }

    pub fn is_terminal(&self, state: AgentState) -> bool {
        self.valid_next_states(state).is_empty()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn valid_next_states_matches_the_real_state_machine() {
        let manager = LifecycleManager::new("r", "s", "g");
        let transitions = StateTransitions::new(&manager);
        let next = transitions.valid_next_states(AgentState::Executing);
        assert!(next.contains(&AgentState::Suspended));
        assert!(next.contains(&AgentState::Retired));
        assert!(next.contains(&AgentState::Upgrading));
        assert!(!next.contains(&AgentState::Created));
    }

    #[test]
    fn archived_is_a_real_terminal_state() {
        let manager = LifecycleManager::new("r", "s", "g");
        let transitions = StateTransitions::new(&manager);
        assert!(transitions.is_terminal(AgentState::Archived));
        assert!(!transitions.is_terminal(AgentState::Executing));
    }
}
