// swarms/team_swarm/src/legal.rs
pub struct LegalSwarm;
impl LegalSwarm {
    pub fn get_agents() -> Vec<&'static str> {
        vec!["Regulatory Agent", "Contract Agent", "Policy Agent", "Privacy Agent", "Licensing Agent", "Legal Research Agent"]
    }
}
