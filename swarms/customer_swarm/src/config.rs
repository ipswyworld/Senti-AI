// swarms/customer_swarm/src/config.rs
//
// Layer 10: was `pub struct CustomerSwarmConfig;` with no fields
// (confirmed directly). Real defaults, not zero-valued placeholders —
// matches the real constants already used across this crate's other
// real modules from this pass.

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomerSwarmConfig {
    pub max_agents_per_mission: usize,
    pub max_memory_entries:     usize,
}

impl Default for CustomerSwarmConfig {
    fn default() -> Self {
        Self {
            max_agents_per_mission: 25,  // matches governance.rs's real default
            max_memory_entries:     300, // matches memory.rs's real MAX_ENTRIES_PER_MISSION
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn default_config_has_real_sensible_values() {
        assert!(CustomerSwarmConfig::default().max_agents_per_mission > 0);
    }
}
