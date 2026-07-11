// agents/base/src/base_agent.rs
// BaseAgent trait specification
//
// Layer 10: `execute(&mut self)` took no parameters and every one of
// the 8 templates just returned `Ok(())` — confirmed by reading them
// directly. There was no way for a real implementation to receive a
// task, so this signature itself was the actual bug, not just the
// bodies. `execute` now takes a real `AgentTask` and returns a real
// `AgentOutput` (execution.rs) — every other lifecycle method
// (initialize/pause/resume/shutdown) legitimately has no per-call input
// and is left unchanged.

use crate::errors::AgentError;
use crate::execution::{AgentTask, AgentOutput};
use async_trait::async_trait;
use serde_json::{json, Value};

#[async_trait]
pub trait BaseAgent: Send + Sync {
    async fn initialize(&mut self) -> Result<(), AgentError>;
    async fn execute(&mut self, task: AgentTask) -> Result<AgentOutput, AgentError>;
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
