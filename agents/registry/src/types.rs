// agents/registry/src/types.rs
// RegistryState enum definition

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RegistryState {
    Registering,
    Active,
    Busy,
    Suspended,
    Recovering,
    Offline,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AgentCategory {
    Team,
    Platform,
    Customer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AgentStatus {
    Initializing,
    Registering,
    Available,
    Busy,
    Suspended,
    Retired,
    Failed,
}
