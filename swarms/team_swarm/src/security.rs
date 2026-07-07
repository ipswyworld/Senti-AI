// swarms/team_swarm/src/security.rs
pub struct SecuritySwarm;
impl SecuritySwarm {
    pub fn get_agents() -> Vec<&'static str> {
        vec!["Threat Detection Agent", "Security Audit Agent", "Access Review Agent", "IAM Agent", "Vulnerability Agent", "SOC Agent", "Incident Response Agent", "Compliance Agent"]
    }
}
