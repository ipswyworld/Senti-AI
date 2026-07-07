// agents/base/src/registry.rs
// RegistryIntegration trait definition representing agent registry bindings

use async_trait::async_trait;
use crate::errors::AgentError;

#[async_trait]
pub trait RegistryIntegration {
    async fn register(&mut self) -> Result<(), AgentError>;
    async fn unregister(&mut self) -> Result<(), AgentError>;
    async fn heartbeat(&mut self) -> Result<(), AgentError>;
    async fn discover(&mut self) -> Result<(), AgentError>;
    async fn update(&mut self) -> Result<(), AgentError>;
}
