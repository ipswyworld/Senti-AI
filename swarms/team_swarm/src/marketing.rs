// swarms/team_swarm/src/marketing.rs
pub struct MarketingSwarm;
impl MarketingSwarm {
    pub fn get_agents() -> Vec<&'static str> {
        vec!["SEO Agent", "Campaign Agent", "Content Agent", "Analytics Agent", "Social Media Agent", "Branding Agent"]
    }
}
