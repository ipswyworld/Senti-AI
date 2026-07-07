// agents/base/src/context.rs
// AgentContext and ContextWindow structures definition

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentContext {
    pub tenant_id:       String,
    pub mission_id:      String,
    pub swarm_id:        String,
    pub conversation_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextWindow {
    pub working_tokens:      usize,
    pub compressed_tokens:   usize,
    pub retrieved_documents: usize,
}
