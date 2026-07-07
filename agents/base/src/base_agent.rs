// agents/base/src/base_agent.rs
// BaseAgent trait specification

use crate::errors::AgentError;
use async_trait::async_trait;
use serde_json::{json, Value};

#[async_trait]
pub trait BaseAgent: Send + Sync {
    async fn initialize(&mut self) -> Result<(), AgentError>;
    async fn execute(&mut self) -> Result<(), AgentError>;
    async fn pause(&mut self) -> Result<(), AgentError>;
    async fn resume(&mut self) -> Result<(), AgentError>;
    async fn shutdown(&mut self) -> Result<(), AgentError>;
    
    fn health_snapshot(&self) -> Value {
        json!({
            "uptime_s": 0,
            "last_active_at": Value::Null,
            "missions_handled": 0,
            "error_count": 0,
            "memory_usage_kb": 0,
        })
    }
}
