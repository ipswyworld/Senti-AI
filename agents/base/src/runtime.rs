// agents/base/src/runtime.rs
// RuntimeAgent and RuntimeIntegration trait definitions

use async_trait::async_trait;
use crate::errors::AgentError;

#[async_trait]
pub trait RuntimeAgent {
    async fn tick(&mut self) -> Result<(), AgentError>;
    async fn heartbeat(&mut self) -> Result<(), AgentError>;
    async fn health(&mut self) -> Result<(), AgentError>;
    async fn metrics(&mut self) -> Result<(), AgentError>;
}

#[async_trait]
pub trait RuntimeIntegration {
    async fn runtime_start(&mut self) -> Result<(), AgentError>;
    async fn runtime_stop(&mut self) -> Result<(), AgentError>;
    async fn runtime_tick(&mut self) -> Result<(), AgentError>;
    async fn synchronize(&mut self) -> Result<(), AgentError>;
}
