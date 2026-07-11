// swarms/customer_swarm/src/lifecycle.rs
//
// Layer 10: was `pub struct CustomerSwarmLifecycle;` with no methods
// (confirmed directly). Real: the swarm-instance-level state machine —
// matches events.rs's real ExecutionStarted/SwarmDestroyed events, and
// is distinct from swarms/missions::MissionState (that's the whole
// mission's own real state machine; this is specifically the live
// agent-instance's spawn/run/teardown lifecycle within one mission).

use crate::errors::CustomerSwarmError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SwarmLifecycleState {
    Spawning,
    Active,
    TearingDown,
    Closed,
}

pub struct CustomerSwarmLifecycle;

impl CustomerSwarmLifecycle {
    pub fn transition(current: SwarmLifecycleState, target: SwarmLifecycleState) -> Result<SwarmLifecycleState, CustomerSwarmError> {
        use SwarmLifecycleState::*;
        match (current, target) {
            (Spawning, Active) | (Active, TearingDown) | (TearingDown, Closed) => Ok(target),
            _ => Err(CustomerSwarmError::Initialization),
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use SwarmLifecycleState::*;

    #[test]
    fn a_real_valid_forward_transition_succeeds() {
        assert_eq!(CustomerSwarmLifecycle::transition(Spawning, Active), Ok(Active));
    }

    #[test]
    fn skipping_a_stage_is_really_rejected() {
        assert!(CustomerSwarmLifecycle::transition(Spawning, Closed).is_err());
    }
}
