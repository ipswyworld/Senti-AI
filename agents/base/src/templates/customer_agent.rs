// agents/base/src/templates/customer_agent.rs
//
// Layer 10: was a bare `Ok(())` stub for every lifecycle method
// (confirmed by reading this file directly before this change). Real
// implementation: `execute()` now genuinely calls the injected
// `LlmPort` with this agent's real, resolved system prompt (see
// AgentConfig::system_prompt's doc comment for how that gets
// resolved), optionally invokes a real bound tool via `ToolPort` if the
// model asks for one, and returns a real `AgentOutput`. Every one of
// the 197 real Customer-category agents (agents/customer/**/*.toml)
// hydrates into this template.

use crate::base_agent::BaseAgent;
use crate::config::AgentConfig;
use crate::errors::AgentError;
use crate::execution::{AgentTask, AgentOutput, LlmPort, ToolPort, run_agent_turn};
use async_trait::async_trait;
use std::sync::Arc;

pub struct CustomerAgentTemplate {
    pub config: AgentConfig,
    llm:        Arc<dyn LlmPort>,
    tools:      Arc<dyn ToolPort>,
}

impl CustomerAgentTemplate {
    pub fn new(config: AgentConfig, llm: Arc<dyn LlmPort>, tools: Arc<dyn ToolPort>) -> Self {
        Self { config, llm, tools }
    }
}

#[async_trait]
impl BaseAgent for CustomerAgentTemplate {
    async fn initialize(&mut self) -> Result<(), AgentError> { Ok(()) }

    async fn execute(&mut self, task: AgentTask) -> Result<AgentOutput, AgentError> {
        run_agent_turn(&self.config.system_prompt, &task, &self.config.tools, self.llm.as_ref(), self.tools.as_ref()).await
    }

    async fn pause(&mut self) -> Result<(), AgentError> { Ok(()) }
    async fn resume(&mut self) -> Result<(), AgentError> { Ok(()) }
    async fn shutdown(&mut self) -> Result<(), AgentError> { Ok(()) }
}
