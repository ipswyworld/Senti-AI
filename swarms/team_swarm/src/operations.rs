// swarms/team_swarm/src/operations.rs
pub struct OperationsSwarm;
impl OperationsSwarm {
    pub fn get_agents() -> Vec<&'static str> {
        vec!["Monitoring Agent", "Capacity Planning Agent", "Performance Agent", "Reliability Agent", "Runtime Agent", "Infrastructure Health Agent", "Scaling Agent"]
    }
}
