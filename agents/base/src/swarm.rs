// agents/base/src/swarm.rs
// SwarmMembership structure and SwarmMember trait definition

use async_trait::async_trait;
use crate::errors::AgentError;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwarmMembership {
    pub swarm_id:   String,
    pub swarm_name: String,
    pub supervisor: String,
    pub role:       String,
}

#[async_trait]
pub trait SwarmMember {
    async fn join_swarm(&mut self) -> Result<(), AgentError>;
    async fn leave_swarm(&mut self) -> Result<(), AgentError>;
    async fn synchronize(&mut self) -> Result<(), AgentError>;
}
