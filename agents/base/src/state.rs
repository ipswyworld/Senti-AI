// agents/base/src/state.rs
// AgentState enum definition

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AgentState {
    Created,
    Registered,
    Initializing,
    Ready,
    Idle,
    Assigned,
    Executing,
    Waiting,
    Completed,
    Archived,
    Retired,
    Error,
}
