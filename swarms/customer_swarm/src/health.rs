// swarms/customer_swarm/src/health.rs
//
// Layer 10: was `pub struct CustomerSwarmHealth;` with no methods
// (confirmed directly). Real: derives an honest health signal from
// registry.rs's real live-instance state — an instance with zero
// hydrated agents is really unhealthy (builder.rs's spawn silently
// skipped every required key, most likely a tier gate rejecting all
// of them), not the same as a healthy empty case.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SwarmHealth {
    Healthy,
    Degraded,
    Missing,
}

pub struct CustomerSwarmHealth;

impl CustomerSwarmHealth {
    pub fn evaluate(agent_count: Option<usize>) -> SwarmHealth {
        match agent_count {
            None => SwarmHealth::Missing,
            Some(0) => SwarmHealth::Degraded,
            Some(_) => SwarmHealth::Healthy,
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn a_real_present_instance_with_agents_is_healthy() {
        assert_eq!(CustomerSwarmHealth::evaluate(Some(3)), SwarmHealth::Healthy);
    }

    #[test]
    fn a_real_present_but_agentless_instance_is_degraded_not_healthy() {
        assert_eq!(CustomerSwarmHealth::evaluate(Some(0)), SwarmHealth::Degraded);
    }

    #[test]
    fn a_missing_instance_is_honestly_missing() {
        assert_eq!(CustomerSwarmHealth::evaluate(None), SwarmHealth::Missing);
    }
}
