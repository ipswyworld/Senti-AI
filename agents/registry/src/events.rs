// agents/registry/src/events.rs
// RegistryEvent enum definition matching specification

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RegistryEvent {
    AgentRegistered { agent_id: String },
    AgentUpdated { agent_id: String },
    AgentRemoved { agent_id: String },
    HeartbeatReceived { agent_id: String },
    CapabilityUpdated { agent_id: String },
    PermissionChanged { agent_id: String },
    HealthChanged { agent_id: String },
    RegistryRecovered,
    RegistryFailure { error_msg: String },
}
