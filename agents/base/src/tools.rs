// agents/base/src/tools.rs
// ToolRequest structure and ToolManager trait definitions

use async_trait::async_trait;
use crate::errors::AgentError;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolRequest {
    pub tool:    String,
    pub action:  String,
    pub payload: String,
}

#[async_trait]
pub trait ToolManager {
    async fn discover(&mut self) -> Result<(), AgentError>;
    async fn execute(&mut self) -> Result<(), AgentError>;
    async fn validate(&mut self) -> Result<(), AgentError>;
}

#[async_trait]
pub trait ToolAccess {
    async fn execute_tool(&mut self) -> Result<(), AgentError>;
}
