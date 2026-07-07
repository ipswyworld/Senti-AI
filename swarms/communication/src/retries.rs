// swarms/communication/src/retries.rs
// RetryPolicy structure definition

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetryPolicy {
    pub max_attempts: u32,
    pub backoff_ms:   u64,
    pub exponential:  bool,
}
