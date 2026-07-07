// agents/registry/src/heartbeat.rs
// AgentHeartbeat structure definition

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentHeartbeat {
    pub timestamp:   String,
    pub cpu:         f32,
    pub ram:         f32,
    pub latency_ms:  u64,
    pub active_jobs: u32,
}
