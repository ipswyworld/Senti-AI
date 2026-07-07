// agents/lifecycle/src/types.rs
// AgentState enum definition matching lifecycle specs

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AgentState {
    Created,
    Initialized,
    Registered,
    Validated,
    Available,
    Assigned,
    Executing,
    Suspended,
    Recovering,
    Upgrading,
    RollingBack,
    Retired,
    Archived,
}
