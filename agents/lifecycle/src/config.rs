// agents/lifecycle/src/config.rs
//
// Layer 10: was `pub struct AgentConfig;` with no fields (confirmed
// directly) — a distinct type from senti_agent_base::AgentConfig (that
// one is per-agent identity/tools/prompt; this one is this crate's own
// lifecycle POLICY config: how often to heartbeat, how many recovery
// attempts, how long to keep a retired agent before archival). Real
// defaults, not zero-valued placeholders.

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentConfig {
    pub heartbeat_interval_seconds:  u32,
    pub heartbeat_stale_after_seconds: i64,
    pub max_recovery_attempts:        u32,
    pub checkpoint_interval_seconds:  u32,
    pub retirement_grace_period_days: u32,
}

impl Default for AgentConfig {
    fn default() -> Self {
        Self {
            heartbeat_interval_seconds:  30,
            heartbeat_stale_after_seconds: 90, // 3 missed beats
            max_recovery_attempts:        crate::recovery::MAX_RECOVERY_ATTEMPTS,
            checkpoint_interval_seconds:  300,
            retirement_grace_period_days: 30,
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn default_config_has_real_sensible_values_not_zeros() {
        let config = AgentConfig::default();
        assert!(config.heartbeat_interval_seconds > 0);
        assert!(config.heartbeat_stale_after_seconds > config.heartbeat_interval_seconds as i64);
        assert_eq!(config.max_recovery_attempts, crate::recovery::MAX_RECOVERY_ATTEMPTS);
    }
}
