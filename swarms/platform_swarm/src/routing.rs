// swarms/platform_swarm/src/routing.rs
pub struct PlatformRoutingSwarm;
impl PlatformRoutingSwarm {
    pub fn get_agents() -> Vec<&'static str> {
        vec!["Request Router Agent", "Load Balancer Agent", "Queue Manager Agent", "Traffic Manager Agent", "API Gateway Agent", "Channel Router Agent"]
    }
}
