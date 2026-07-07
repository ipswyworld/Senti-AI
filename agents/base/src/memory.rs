// agents/base/src/memory.rs
// MemoryReference, MemoryContext, MemoryAccess and MemoryProvider trait definitions

use uuid::Uuid;
use async_trait::async_trait;
use crate::errors::AgentError;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct MemoryReference {
    pub tenant_id:       Uuid,
    pub user_id:         Option<Uuid>,
    pub mission_id:      Option<Uuid>,
    pub swarm_id:        Option<Uuid>,
    pub conversation_id: Option<Uuid>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct MemoryContext {
    pub working_context:   String,
    pub retrieved_context: Vec<String>,
    pub summaries:         Vec<String>,
    pub knowledge_refs:    Vec<String>,
}

#[async_trait]
pub trait MemoryAccess {
    async fn load_context(&mut self) -> Result<(), AgentError>;
    async fn save_context(&mut self) -> Result<(), AgentError>;
    async fn recall(&mut self) -> Result<(), AgentError>;
    async fn remember(&mut self) -> Result<(), AgentError>;
}

#[async_trait]
pub trait MemoryProvider {
    async fn load_working_memory(&mut self) -> Result<(), AgentError>;
    async fn load_semantic_memory(&mut self) -> Result<(), AgentError>;
    async fn load_episode_memory(&mut self) -> Result<(), AgentError>;
    async fn load_procedural_memory(&mut self) -> Result<(), AgentError>;
    async fn persist_memory(&mut self) -> Result<(), AgentError>;
    async fn compress_memory(&mut self) -> Result<(), AgentError>;
    async fn forget(&mut self) -> Result<(), AgentError>;
}
