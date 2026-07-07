// swarms/platform_swarm/src/governance.rs
pub struct PlatformGovernanceSwarm;
impl PlatformGovernanceSwarm {
    pub fn get_agents() -> Vec<&'static str> {
        vec!["Policy Agent", "Audit Agent", "Compliance Agent", "Budget Agent", "Approval Agent"]
    }
}
