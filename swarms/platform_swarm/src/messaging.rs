// swarms/platform_swarm/src/messaging.rs
pub struct PlatformMessagingSwarm;
impl PlatformMessagingSwarm {
    pub fn get_agents() -> Vec<&'static str> {
        vec!["Event Bus Agent", "Kafka Agent", "Redis Agent", "Notification Agent", "Email Agent", "SMS Agent", "Webhook Agent"]
    }
}
