// swarms/team_swarm/src/support.rs
pub struct SupportSwarm;
impl SupportSwarm {
    pub fn get_agents() -> Vec<&'static str> {
        vec!["Customer Success Agent", "Ticket Agent", "Knowledge Base Agent", "Community Agent", "Documentation Agent"]
    }
}
