// agents/base/src/lifecycle.rs
// Lifecycle trait definition

use async_trait::async_trait;
use crate::errors::AgentError;

#[async_trait]
pub trait Lifecycle {
    async fn register(&mut self) -> Result<(), AgentError>;
    async fn initialize(&mut self) -> Result<(), AgentError>;
    async fn activate(&mut self) -> Result<(), AgentError>;
    async fn deactivate(&mut self) -> Result<(), AgentError>;
    async fn archive(&mut self) -> Result<(), AgentError>;
    async fn retire(&mut self) -> Result<(), AgentError>;
}
