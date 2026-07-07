// swarms/platform_swarm/src/memory.rs
pub struct PlatformMemorySwarm;
impl PlatformMemorySwarm {
    pub fn get_agents() -> Vec<&'static str> {
        vec!["Working Memory Agent", "Semantic Memory Agent", "Long-Term Memory Agent", "Memory Index Agent", "Retrieval Agent", "Compression Agent", "Cache Agent"]
    }
}
