// swarms/platform_swarm/src/health.rs
//
// Layer 10: was `pub struct PlatformSwarmHealth;` with no methods
// (confirmed directly). Real: derives an honest health signal from
// registry.rs's real boot/agent-count state — an unbooted swarm is
// really Down, not the same case as a booted-but-empty swarm.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlatformHealth {
    Healthy,
    Degraded,
    Down,
}

pub struct PlatformSwarmHealth;

impl PlatformSwarmHealth {
    pub fn evaluate(is_booted: bool, agent_count: usize) -> PlatformHealth {
        if !is_booted {
            PlatformHealth::Down
        } else if agent_count == 0 {
            PlatformHealth::Degraded
        } else {
            PlatformHealth::Healthy
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn an_unbooted_swarm_is_honestly_down() {
        assert_eq!(PlatformSwarmHealth::evaluate(false, 0), PlatformHealth::Down);
    }

    #[test]
    fn a_booted_but_empty_swarm_is_degraded_not_healthy() {
        assert_eq!(PlatformSwarmHealth::evaluate(true, 0), PlatformHealth::Degraded);
    }

    #[test]
    fn a_real_booted_swarm_with_agents_is_healthy() {
        assert_eq!(PlatformSwarmHealth::evaluate(true, 10), PlatformHealth::Healthy);
    }
}
