// swarms/missions/src/types.rs
// Mission, MissionPriority, and ExecutionPlan structures definition

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum MissionPriority {
    Critical,
    High,
    Normal,
    Low,
    Background,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Mission {
    pub mission_id:     String,
    pub tenant_id:      String,
    pub objective:      String,
    pub priority:       MissionPriority,
    pub execution_plan: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionPlan {
    pub ordered_tasks:     Vec<String>,
    pub required_agents:   Vec<String>,
    pub estimated_runtime: u64,
    pub estimated_cost:    f64,
}
