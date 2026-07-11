// agents/base/src/templates/specialist_agent.rs
//
// Layer 10: was a bare `Ok(())` stub (confirmed directly). Covers
// every agent whose TOML `template` field is "Specialist" — the deep-domain-expert template (e.g. accounting.payroll, tax.vat).
// Same real shared execution core (agents/base/src/execution.rs's
// run_agent_turn) as every other template for this first pass — real,
// honest scope note: a Specialist's real differentiation is its narrow, real tool binding set (usually one tight domain), not a different code path.

use crate::base_agent::BaseAgent;
use crate::config::AgentConfig;
use crate::errors::AgentError;
use crate::execution::{AgentTask, AgentOutput, LlmPort, ToolPort, run_agent_turn};
use async_trait::async_trait;
use std::sync::Arc;

pub struct SpecialistAgentTemplate {
    pub config: AgentConfig,
    llm:        Arc<dyn LlmPort>,
    tools:      Arc<dyn ToolPort>,
}

impl SpecialistAgentTemplate {
    pub fn new(config: AgentConfig, llm: Arc<dyn LlmPort>, tools: Arc<dyn ToolPort>) -> Self {
        Self { config, llm, tools }
    }
}

#[async_trait]
impl BaseAgent for SpecialistAgentTemplate {
    async fn initialize(&mut self) -> Result<(), AgentError> { Ok(()) }

    async fn execute(&mut self, task: AgentTask) -> Result<AgentOutput, AgentError> {
        run_agent_turn(&self.config.system_prompt, &task, &self.config.tools, self.llm.as_ref(), self.tools.as_ref()).await
    }

    async fn pause(&mut self) -> Result<(), AgentError> { Ok(()) }
    async fn resume(&mut self) -> Result<(), AgentError> { Ok(()) }
    async fn shutdown(&mut self) -> Result<(), AgentError> { Ok(()) }
}
