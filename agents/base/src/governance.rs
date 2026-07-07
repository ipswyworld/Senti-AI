// agents/base/src/governance.rs
// Governed trait definition

use async_trait::async_trait;
use crate::errors::AgentError;

#[async_trait]
pub trait Governed {
    async fn validate_permissions(&mut self) -> Result<(), AgentError>;
    async fn validate_policy(&mut self) -> Result<(), AgentError>;
    async fn audit(&mut self) -> Result<(), AgentError>;
}
