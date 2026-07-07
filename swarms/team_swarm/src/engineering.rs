// swarms/team_swarm/src/engineering.rs
pub struct EngineeringSwarm;
impl EngineeringSwarm {
    pub fn get_agents() -> Vec<&'static str> {
        vec!["Backend Agent", "Frontend Agent", "Mobile Agent", "Infrastructure Agent", "DevOps Agent", "Architecture Agent", "Code Review Agent", "Release Agent", "Build Agent", "Documentation Agent"]
    }
}
