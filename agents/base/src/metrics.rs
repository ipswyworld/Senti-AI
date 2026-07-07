// agents/base/src/metrics.rs
// RuntimeMetrics and AgentMetrics structures definition

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeMetrics {
    pub total_missions:    u64,
    pub completed:         u64,
    pub failed:            u64,
    pub retries:           u64,
    pub average_latency_ms:u64,
    pub average_cpu:       f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentMetrics {
    pub missions_completed: u64,
    pub missions_failed:    u64,
    pub average_runtime_ms: u64,
    pub tool_calls:         u64,
    pub worker_calls:       u64,
}
