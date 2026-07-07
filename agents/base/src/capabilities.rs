// agents/base/src/capabilities.rs
// AgentCapabilities structure definition representing agent capabilities

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentCapabilities {
    pub reasoning:     bool,
    pub planning:      bool,
    pub execution:     bool,
    pub delegation:    bool,
    pub memory_access: bool,
    pub tool_access:   bool,
    pub worker_access: bool,
    pub communication: bool,
    pub supervision:   bool,
}
