// swarms/platform_swarm/src/monitoring.rs
pub struct PlatformMonitoringSwarm;
impl PlatformMonitoringSwarm {
    pub fn get_agents() -> Vec<&'static str> {
        vec!["Health Agent", "Metrics Agent", "Logging Agent", "Alert Agent", "Telemetry Agent", "Dashboard Agent"]
    }
}
