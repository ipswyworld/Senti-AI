// swarms/control_plane/src/governance.rs
// SwarmPolicy, ApprovalState and MissionBudget definitions

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwarmPolicy {
    pub policy_id:              String,
    pub name:                   String,
    pub max_runtime_seconds:    u64,
    pub max_agents:             u32,
    pub max_parallel_tasks:     u32,
    pub allow_tool_execution:   bool,
    pub allow_worker_execution: bool,
    pub require_hitl:           bool,
    pub security_level:         String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ApprovalState {
    Pending,
    Approved,
    Rejected,
    Expired,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MissionBudget {
    pub cpu_seconds:  u64,
    pub gpu_seconds:  u64,
    pub token_limit:  u64,
    pub tool_limit:   u64,
    pub worker_limit: u64,
}
