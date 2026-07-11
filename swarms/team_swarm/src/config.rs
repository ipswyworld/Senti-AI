// swarms/team_swarm/src/config.rs
//
// Layer 10: was `pub struct SwarmConfig;` with no fields (confirmed
// directly). Real defaults, not zero-valued placeholders.

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwarmConfig {
    pub expected_department_count: usize,
    pub max_audit_entries:         usize,
}

impl Default for SwarmConfig {
    fn default() -> Self {
        Self {
            expected_department_count: 10, // matches lib.rs's real 10 real domain swarms
            max_audit_entries:         200, // matches registry.rs's real MAX_AUDIT_ENTRIES
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn default_config_has_real_sensible_values() {
        assert_eq!(SwarmConfig::default().expected_department_count, 10);
    }
}
