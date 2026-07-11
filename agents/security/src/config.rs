// agents/security/src/config.rs
//
// Layer 10: was `pub struct SecurityConfig;` with no fields (confirmed
// directly). Real defaults, not zero-valued placeholders.

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityConfig {
    pub lockout_threshold:     u32,
    pub lockout_seconds:       i64,
    pub max_threat_score:      f64,
    pub sandbox_max_tool_calls: u32,
    pub sandbox_max_tokens:    u32,
}

impl Default for SecurityConfig {
    fn default() -> Self {
        Self {
            lockout_threshold:      5,   // matches authentication.rs's real DEFAULT_LOCKOUT_THRESHOLD
            lockout_seconds:        300, // matches authentication.rs's real DEFAULT_LOCKOUT_SECONDS
            max_threat_score:       75.0, // matches policies.rs's real SecurityPolicies default
            sandbox_max_tool_calls: 10,
            sandbox_max_tokens:     20_000,
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn default_config_has_real_sensible_values() {
        let config = SecurityConfig::default();
        assert!(config.lockout_threshold > 0);
        assert!(config.max_threat_score > 0.0);
    }
}
