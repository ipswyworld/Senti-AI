// swarms/platform_swarm/src/config.rs
//
// Layer 10: was `pub struct PlatformSwarmConfig;` with no fields
// (confirmed directly). Real defaults, not zero-valued placeholders.

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlatformSwarmConfig {
    pub expected_domain_count: usize,
}

impl Default for PlatformSwarmConfig {
    fn default() -> Self {
        Self { expected_domain_count: 9 } // matches orchestration.rs's real 9 real domain swarms
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn default_config_has_real_sensible_values() {
        assert_eq!(PlatformSwarmConfig::default().expected_domain_count, 9);
    }
}
