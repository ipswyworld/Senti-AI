// agents/base/src/templates/team_agent.rs
//
// Layer 10: was a bare `Ok(())` stub (confirmed directly). Covers
// 122 real Team-category agents (agents/team/**/*.toml — internal staff-facing: engineering, finance, hr, legal, marketing, sales, security, etc.).
// Same real shared execution core (agents/base/src/execution.rs's
// run_agent_turn) as every other template for this first pass — real,
// honest scope note: a Team agent's real differentiation (e.g. internal-only tool scopes, no customer-facing tone constraints) already lives in its real permission_scopes/department TOML fields and the synthesized-prompt logic, not in a different execution path.

use crate::base_agent::BaseAgent;
use crate::config::AgentConfig;
use crate::errors::AgentError;
use crate::execution::{AgentTask, AgentOutput, LlmPort, ToolPort, run_agent_turn};
use async_trait::async_trait;
use std::sync::Arc;

pub struct TeamAgentTemplate {
    pub config: AgentConfig,
    llm:        Arc<dyn LlmPort>,
    tools:      Arc<dyn ToolPort>,
}

impl TeamAgentTemplate {
    pub fn new(config: AgentConfig, llm: Arc<dyn LlmPort>, tools: Arc<dyn ToolPort>) -> Self {
        Self { config, llm, tools }
    }
}

#[async_trait]
impl BaseAgent for TeamAgentTemplate {
    async fn initialize(&mut self) -> Result<(), AgentError> { Ok(()) }

    async fn execute(&mut self, task: AgentTask) -> Result<AgentOutput, AgentError> {
        run_agent_turn(&self.config.system_prompt, &task, &self.config.tools, self.llm.as_ref(), self.tools.as_ref()).await
    }

    async fn pause(&mut self) -> Result<(), AgentError> { Ok(()) }
    async fn resume(&mut self) -> Result<(), AgentError> { Ok(()) }
    async fn shutdown(&mut self) -> Result<(), AgentError> { Ok(()) }
}
