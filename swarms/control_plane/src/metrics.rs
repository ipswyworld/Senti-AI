// swarms/control_plane/src/metrics.rs
// CostReport and SwarmMetrics structures definition

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CostReport {
    pub total_cost:   f64,
    pub compute_cost: f64,
    pub model_cost:   f64,
    pub api_cost:     f64,
    pub storage_cost: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwarmMetrics {
    pub active_agents:     u32,
    pub completed_agents:  u32,
    pub failed_agents:     u32,
    pub execution_time_ms: u64,
    pub cpu_usage:         f32,
    pub memory_usage:      f32,
}
