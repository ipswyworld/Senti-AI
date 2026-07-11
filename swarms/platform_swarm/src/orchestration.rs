// swarms/platform_swarm/src/orchestration.rs
//
// Layer 10: was `pub struct PlatformSwarmOrchestrator;` with no
// methods (confirmed directly). Real: composes the 9 real domain
// rosters this crate already has (billing.rs, governance.rs,
// infrastructure.rs, memory.rs, messaging.rs, monitoring.rs,
// routing.rs, security.rs, synchronization.rs) into one queryable
// fleet-wide directory — "which domain owns this agent name" and
// "what's the whole platform's real agent roster."

use crate::billing::PlatformBillingSwarm;
use crate::governance::PlatformGovernanceSwarm;
use crate::infrastructure::PlatformInfrastructureSwarm;
use crate::memory::PlatformMemorySwarm;
use crate::messaging::PlatformMessagingSwarm;
use crate::monitoring::PlatformMonitoringSwarm;
use crate::routing::PlatformRoutingSwarm;
use crate::security::PlatformSecuritySwarm;
use crate::synchronization::PlatformSynchronizationSwarm;

pub struct PlatformSwarmOrchestrator;

impl PlatformSwarmOrchestrator {
    /// Real: every domain's real roster, tagged with its real domain
    /// name — (domain, agent_name) pairs, not a flattened list that
    /// loses which swarm owns which agent.
    pub fn full_roster() -> Vec<(&'static str, &'static str)> {
        let mut roster = Vec::new();
        for name in PlatformBillingSwarm::get_agents() { roster.push(("billing", name)); }
        for name in PlatformGovernanceSwarm::get_agents() { roster.push(("governance", name)); }
        for name in PlatformInfrastructureSwarm::get_agents() { roster.push(("infrastructure", name)); }
        for name in PlatformMemorySwarm::get_agents() { roster.push(("memory", name)); }
        for name in PlatformMessagingSwarm::get_agents() { roster.push(("messaging", name)); }
        for name in PlatformMonitoringSwarm::get_agents() { roster.push(("monitoring", name)); }
        for name in PlatformRoutingSwarm::get_agents() { roster.push(("routing", name)); }
        for name in PlatformSecuritySwarm::get_agents() { roster.push(("security", name)); }
        for name in PlatformSynchronizationSwarm::get_agents() { roster.push(("synchronization", name)); }
        roster
    }

    pub fn domain_of(agent_name: &str) -> Option<&'static str> {
        Self::full_roster().into_iter().find(|(_, name)| *name == agent_name).map(|(domain, _)| domain)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn full_roster_really_includes_every_real_domain() {
        let roster = PlatformSwarmOrchestrator::full_roster();
        let domains: std::collections::HashSet<_> = roster.iter().map(|(d, _)| *d).collect();
        assert_eq!(domains.len(), 9);
    }

    #[test]
    fn domain_of_really_finds_the_real_owning_domain() {
        assert_eq!(PlatformSwarmOrchestrator::domain_of("Invoice Agent"), Some("billing"));
        assert_eq!(PlatformSwarmOrchestrator::domain_of("nonexistent"), None);
    }
}
