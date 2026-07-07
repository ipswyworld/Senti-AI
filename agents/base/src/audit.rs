// agents/base/src/audit.rs
// AuditEntry structure and AuditLogger trait definitions

use async_trait::async_trait;
use crate::errors::AgentError;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEntry {
    pub event:     String,
    pub actor:     String,
    pub mission:   String,
    pub timestamp: String,
    pub outcome:   String,
}

#[async_trait]
pub trait AuditLogger {
    async fn log_audit_event(&self, action: &str, details: &str) -> Result<(), AgentError>;
}
