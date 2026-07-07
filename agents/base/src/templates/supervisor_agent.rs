// agents/base/src/templates/supervisor_agent.rs

use crate::base_agent::BaseAgent;
use crate::config::AgentConfig;
use crate::errors::AgentError;
use async_trait::async_trait;

pub struct SupervisorAgentTemplate {
    pub config: AgentConfig,
}

impl SupervisorAgentTemplate {
    pub fn new(config: AgentConfig) -> Self {
        Self { config }
    }
}

#[async_trait]
impl BaseAgent for SupervisorAgentTemplate {
    async fn initialize(&mut self) -> Result<(), AgentError> { Ok(()) }
    async fn execute(&mut self) -> Result<(), AgentError> { Ok(()) }
    async fn pause(&mut self) -> Result<(), AgentError> { Ok(()) }
    async fn resume(&mut self) -> Result<(), AgentError> { Ok(()) }
    async fn shutdown(&mut self) -> Result<(), AgentError> { Ok(()) }
}
