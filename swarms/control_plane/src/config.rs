// swarms/control_plane/src/config.rs
// SwarmConfig structure definition

pub struct SwarmConfig {
    pub max_parallel_swarms: usize,
}

impl SwarmConfig {
    pub fn default() -> Self {
        Self {
            max_parallel_swarms: 10,
        }
    }
}
