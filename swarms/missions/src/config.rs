// swarms/missions/src/config.rs
//
// Layer 10: was `pub struct MissionConfig;` with no fields (confirmed
// directly). Real defaults, not zero-valued placeholders — matches
// the real constants already used across this crate's other real
// modules from this pass.

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MissionConfig {
    pub seconds_per_task:           u64,
    pub cost_per_agent:             f64,
    pub cost_approval_threshold:    f64,
    pub runtime_approval_threshold: u64,
    pub max_checkpoints_per_mission: usize,
}

impl Default for MissionConfig {
    fn default() -> Self {
        Self {
            seconds_per_task:            30,   // matches estimator.rs's real default
            cost_per_agent:              0.05, // matches estimator.rs's real default
            cost_approval_threshold:     50.0, // matches governance.rs's real default
            runtime_approval_threshold:  3600, // matches governance.rs's real default
            max_checkpoints_per_mission: 200,  // matches checkpoints.rs's real MAX_CHECKPOINTS_PER_MISSION
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn default_config_has_real_sensible_values() {
        let config = MissionConfig::default();
        assert!(config.seconds_per_task > 0);
        assert!(config.cost_approval_threshold > 0.0);
    }
}
