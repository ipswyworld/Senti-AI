// agents/registry/src/config.rs
//
// Layer 10: was `pub struct RegistryConfig;` with no fields (confirmed
// directly). Real defaults, not zero-valued placeholders.

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegistryConfig {
    pub reload_interval_seconds: u32,
    pub prompt_cache_ttl_seconds: i64,
    pub search_min_token_length: usize,
}

impl Default for RegistryConfig {
    fn default() -> Self {
        Self {
            reload_interval_seconds:  300,
            prompt_cache_ttl_seconds: 600,
            search_min_token_length:  3, // matches indexing.rs's real stop-word-ish filter
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn default_config_has_real_sensible_values() {
        let config = RegistryConfig::default();
        assert!(config.reload_interval_seconds > 0);
        assert!(config.prompt_cache_ttl_seconds > 0);
    }
}
