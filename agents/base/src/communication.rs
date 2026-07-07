// agents/base/src/communication.rs
// Communication and CommunicationIntegration trait definitions

use async_trait::async_trait;
use crate::errors::AgentError;

#[async_trait]
pub trait Communication {
    async fn send_to_agent(&mut self) -> Result<(), AgentError>;
    async fn send_to_swarm(&mut self) -> Result<(), AgentError>;
    async fn send_to_runtime(&mut self) -> Result<(), AgentError>;
    async fn publish_event(&mut self) -> Result<(), AgentError>;
    async fn acknowledge(&mut self) -> Result<(), AgentError>;
}

#[async_trait]
pub trait CommunicationIntegration {
    async fn connect(&mut self) -> Result<(), AgentError>;
    async fn disconnect(&mut self) -> Result<(), AgentError>;
}
