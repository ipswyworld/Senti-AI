// agents/base/src/workers.rs
// WorkerRequest structure and WorkerManager trait definitions

use async_trait::async_trait;
use crate::errors::AgentError;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkerRequest {
    pub worker:  String,
    pub task:    String,
    pub payload: String,
}

#[async_trait]
pub trait WorkerManager {
    async fn dispatch(&mut self) -> Result<(), AgentError>;
    async fn monitor(&mut self) -> Result<(), AgentError>;
    async fn retry(&mut self) -> Result<(), AgentError>;
    async fn cancel(&mut self) -> Result<(), AgentError>;
}

#[async_trait]
pub trait WorkerAccess {
    async fn dispatch_worker(&mut self) -> Result<(), AgentError>;
}
