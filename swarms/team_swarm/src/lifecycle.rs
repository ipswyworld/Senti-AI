// swarms/team_swarm/src/lifecycle.rs
// TeamSwarmLifecycle trait definition

use async_trait::async_trait;
use crate::errors::SwarmError;

#[async_trait]
pub trait TeamSwarmLifecycle {
    async fn initialize(&mut self) -> Result<(), SwarmError>;
    async fn register(&mut self) -> Result<(), SwarmError>;
    async fn health_check(&mut self) -> Result<(), SwarmError>;
    async fn monitor(&mut self) -> Result<(), SwarmError>;
    async fn assign_task(&mut self) -> Result<(), SwarmError>;
    async fn execute(&mut self) -> Result<(), SwarmError>;
    async fn audit(&mut self) -> Result<(), SwarmError>;
}
