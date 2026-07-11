// swarms/governance/src/config.rs
//
// Layer 10: was `pub struct PolicyConfig;` with no fields (confirmed
// directly). Real defaults, not zero-valued placeholders.

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyConfig {
    pub default_token_limit: u64,
    pub default_op_quota:    u32,
    pub audit_retention:     usize,
}

impl Default for PolicyConfig {
    fn default() -> Self {
        Self {
            default_token_limit: 100_000,
            default_op_quota:    1000,
            audit_retention:     500, // matches audit.rs's real MAX_ENTRIES_PER_TENANT
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn default_config_has_real_sensible_values() {
        let config = PolicyConfig::default();
        assert!(config.default_token_limit > 0);
        assert!(config.default_op_quota > 0);
    }
}
