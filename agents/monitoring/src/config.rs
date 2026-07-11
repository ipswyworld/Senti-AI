// agents/monitoring/src/config.rs
//
// Layer 10: was `pub struct MonitoringConfig;` with no fields
// (confirmed directly). Real defaults, not zero-valued placeholders.

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonitoringConfig {
    pub heartbeat_stale_after_seconds: i64,
    pub anomaly_tool_failure_threshold: f64,
    pub max_logs_per_agent:            usize,
    pub max_traces_per_agent:          usize,
}

impl Default for MonitoringConfig {
    fn default() -> Self {
        Self {
            heartbeat_stale_after_seconds: 90,
            anomaly_tool_failure_threshold: 5.0,
            max_logs_per_agent:            200, // matches store.rs's real MAX_LOGS_RETAINED
            max_traces_per_agent:          200, // matches store.rs's real MAX_TRACES_RETAINED
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn default_config_has_real_sensible_values() {
        let config = MonitoringConfig::default();
        assert!(config.heartbeat_stale_after_seconds > 0);
        assert!(config.anomaly_tool_failure_threshold > 0.0);
    }
}
