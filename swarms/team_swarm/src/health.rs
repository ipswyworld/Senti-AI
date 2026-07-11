// swarms/team_swarm/src/health.rs
//
// Layer 10: was `pub struct SwarmHealthReport;` with no fields
// (confirmed directly). Real: a real structured health snapshot
// derived from registry.rs's real boot/agent-count state, plus a
// composer function — the concrete data behind events.rs's real
// HealthAlert event.

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SwarmHealthReport {
    pub is_booted:    bool,
    pub agent_count:  usize,
    pub healthy:      bool,
}

impl SwarmHealthReport {
    pub fn compose(is_booted: bool, agent_count: usize) -> Self {
        Self { is_booted, agent_count, healthy: is_booted && agent_count > 0 }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn an_unbooted_swarm_is_honestly_unhealthy() {
        assert!(!SwarmHealthReport::compose(false, 0).healthy);
    }

    #[test]
    fn a_real_booted_swarm_with_agents_is_healthy() {
        assert!(SwarmHealthReport::compose(true, 10).healthy);
    }
}
