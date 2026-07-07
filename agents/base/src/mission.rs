// agents/base/src/mission.rs
// MissionAssignment structure and MissionExecution trait definition

use async_trait::async_trait;
use crate::errors::AgentError;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MissionAssignment {
    pub mission_id: String,
    pub task_id:    String,
    pub swarm_id:   String,
    pub priority:   String,
}

#[async_trait]
pub trait MissionExecution {
    async fn accept(&mut self) -> Result<(), AgentError>;
    async fn reject(&mut self) -> Result<(), AgentError>;
    async fn execute(&mut self) -> Result<(), AgentError>;
    async fn checkpoint(&mut self) -> Result<(), AgentError>;
    async fn complete(&mut self) -> Result<(), AgentError>;
    async fn fail(&mut self) -> Result<(), AgentError>;
}
