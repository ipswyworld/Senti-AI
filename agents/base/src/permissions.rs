// agents/base/src/permissions.rs
// AgentPermissions structure definition

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentPermissions {
    pub can_read: bool,
    pub can_write: bool,
    pub can_execute: bool,
    pub can_delegate: bool,
    pub can_spawn: bool,
}
