// agents/base/src/messaging.rs
// AgentMessage model and Messaging trait definitions

use uuid::Uuid;
use chrono::{DateTime, Utc};
use async_trait::async_trait;
use crate::errors::AgentError;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AgentMessage {
    pub id:         Uuid,
    pub sender:     Uuid,
    pub receiver:   Uuid,
    pub mission_id: Option<Uuid>,
    pub swarm_id:   Option<Uuid>,
    pub timestamp:  DateTime<Utc>,
    pub priority:   u8,
    pub event:      String,
    pub payload:    String,
}

#[async_trait]
pub trait Messaging {
    async fn send(&mut self) -> Result<(), AgentError>;
    async fn receive(&mut self) -> Result<(), AgentError>;
    async fn broadcast(&mut self) -> Result<(), AgentError>;
}
