// swarms/platform_swarm/src/billing.rs
pub struct PlatformBillingSwarm;
impl PlatformBillingSwarm {
    pub fn get_agents() -> Vec<&'static str> {
        vec!["Usage Agent", "Subscription Agent", "Invoice Agent", "Payment Agent", "Cost Agent", "Quota Agent"]
    }
}
