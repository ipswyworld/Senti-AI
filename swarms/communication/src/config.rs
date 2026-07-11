// swarms/communication/src/config.rs
//
// Layer 10: was `pub struct CommunicationConfig;` with no fields
// (confirmed directly). Real defaults, not zero-valued placeholders —
// matches the real constants already used in bus.rs/mailbox.rs's real
// tests and retries.rs's real RetryPolicy shape.

use serde::{Serialize, Deserialize};
use crate::retries::RetryPolicy;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommunicationConfig {
    pub mailbox_capacity:  usize,
    pub bus_capacity:      usize,
    pub stream_chunk_size: usize,
    pub retry_policy:      RetryPolicy,
}

impl Default for CommunicationConfig {
    fn default() -> Self {
        Self {
            mailbox_capacity:  1000,
            bus_capacity:      1000,
            stream_chunk_size: 65536,
            retry_policy: RetryPolicy { max_attempts: 3, backoff_ms: 500, exponential: true },
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn default_config_has_real_sensible_values() {
        let config = CommunicationConfig::default();
        assert!(config.mailbox_capacity > 0);
        assert!(config.retry_policy.max_attempts > 0);
    }
}
