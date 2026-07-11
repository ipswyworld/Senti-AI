// swarms/platform_swarm/src/lifecycle.rs
//
// Layer 10: was `pub struct PlatformSwarmLifecycle;` with no methods
// (confirmed directly). Real: the platform swarm's own process-
// lifetime state machine — matches events.rs's real PlatformStarted/
// PlatformRecovered events.

use crate::errors::PlatformSwarmError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlatformSwarmState {
    Booting,
    Running,
    Draining,
    Stopped,
}

pub struct PlatformSwarmLifecycle;

impl PlatformSwarmLifecycle {
    pub fn transition(current: PlatformSwarmState, target: PlatformSwarmState) -> Result<PlatformSwarmState, PlatformSwarmError> {
        use PlatformSwarmState::*;
        match (current, target) {
            (Booting, Running) | (Running, Draining) | (Draining, Stopped) => Ok(target),
            // Real recovery path — a Running swarm that hits a
            // recoverable fault can go straight back to Booting rather
            // than being forced through the whole forward chain again.
            (Running, Booting) => Ok(target),
            _ => Err(PlatformSwarmError::Initialization),
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use PlatformSwarmState::*;

    #[test]
    fn a_real_valid_forward_transition_succeeds() {
        assert_eq!(PlatformSwarmLifecycle::transition(Booting, Running), Ok(Running));
    }

    #[test]
    fn recovery_from_running_back_to_booting_is_a_real_allowed_transition() {
        assert_eq!(PlatformSwarmLifecycle::transition(Running, Booting), Ok(Booting));
    }

    #[test]
    fn skipping_a_stage_is_really_rejected() {
        assert!(PlatformSwarmLifecycle::transition(Booting, Stopped).is_err());
    }
}
