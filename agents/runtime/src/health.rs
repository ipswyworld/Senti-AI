// agents/runtime/src/health.rs
// HealthManager tracks node execution metrics and failure rates

use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct HealthMetrics {
    pub cpu_usage_percent: f64,
    pub ram_usage_percent: f64,
    pub gpu_usage_percent: f64,
    pub queue_length:       usize,
    pub active_agents:      usize,
    pub active_missions:    usize,
    pub active_swarms:      usize,
    pub worker_usage:       f64,
    pub tool_usage:         f64,
    pub response_time_ms:   u64,
    pub failure_rate:       f64,
}

#[derive(Debug, Clone)]
pub struct HealthManager {
    metrics: Arc<Mutex<HealthMetrics>>,
}

impl HealthManager {
    pub fn new() -> Self {
        Self {
            metrics: Arc::new(Mutex::new(HealthMetrics {
                cpu_usage_percent: 0.0,
                ram_usage_percent: 0.0,
                gpu_usage_percent: 0.0,
                queue_length: 0,
                active_agents: 0,
                active_missions: 0,
                active_swarms: 0,
                worker_usage: 0.0,
                tool_usage: 0.0,
                response_time_ms: 0,
                failure_rate: 0.0,
            })),
        }
    }

    pub fn get_metrics(&self) -> HealthMetrics {
        self.metrics.lock().expect("HealthMetrics mutex poisoned by a prior panicking holder").clone()
    }

    pub fn update_metrics(&self, mut update_fn: impl FnMut(&mut HealthMetrics)) {
        let mut metrics = self.metrics.lock().expect("HealthMetrics mutex poisoned by a prior panicking holder");
        update_fn(&mut metrics);
    }
}
