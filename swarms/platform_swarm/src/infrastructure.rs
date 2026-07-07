// swarms/platform_swarm/src/infrastructure.rs
pub struct PlatformInfrastructureSwarm;
impl PlatformInfrastructureSwarm {
    pub fn get_agents() -> Vec<&'static str> {
        vec!["Runtime Agent", "Cluster Agent", "Container Agent", "Kubernetes Agent", "Scaling Agent", "Storage Agent", "Networking Agent", "Regional Agent", "Failover Agent"]
    }
}
