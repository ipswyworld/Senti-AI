// swarms/control_plane/src/lifecycle.rs
// SwarmLifecycle trait definition

use async_trait::async_trait;
use crate::errors::SwarmControlError;

#[async_trait]
pub trait SwarmLifecycle {
    async fn create(&mut self) -> Result<(), SwarmControlError>;
    async fn validate(&mut self) -> Result<(), SwarmControlError>;
    async fn plan(&mut self) -> Result<(), SwarmControlError>;
    async fn build(&mut self) -> Result<(), SwarmControlError>;
    async fn register(&mut self) -> Result<(), SwarmControlError>;
    async fn start(&mut self) -> Result<(), SwarmControlError>;
    async fn synchronize(&mut self) -> Result<(), SwarmControlError>;
    async fn checkpoint(&mut self) -> Result<(), SwarmControlError>;
    async fn complete(&mut self) -> Result<(), SwarmControlError>;
    async fn archive(&mut self) -> Result<(), SwarmControlError>;
    async fn destroy(&mut self) -> Result<(), SwarmControlError>;
}
