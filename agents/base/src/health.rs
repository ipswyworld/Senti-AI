// agents/base/src/health.rs
// HealthStatus enum, HealthReport and AgentHealth structures definition

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HealthStatus {
    Healthy,
    Warning,
    Busy,
    Degraded,
    Failed,
    Recovering,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthReport {
    pub status:         HealthStatus,
    pub heartbeat_ms:   u64,
    pub cpu_percent:    f32,
    pub memory_percent: f32,
    pub active_missions:u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentHealth {
    pub cpu:     f32,
    pub memory:  f32,
    pub uptime:  u64,
    pub active:  bool,
    pub healthy: bool,
}
