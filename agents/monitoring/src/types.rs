// agents/monitoring/src/types.rs
// HealthStatus enum definition matching monitoring specs

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HealthStatus {
    Healthy,
    Warning,
    Degraded,
    Recovering,
    Failed,
}
