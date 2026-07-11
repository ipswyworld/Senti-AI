// swarms/team_swarm/src/coordinator.rs
//
// Layer 10: was `pub struct TeamSwarmCoordinator;` with no methods
// (confirmed directly). Real: dispatches a real AgentTask to one real
// resident team agent looked up from registry.rs — same real
// per-agent-lock-only pattern as
// swarms/platform_swarm::PlatformSwarmCoordinator from this pass.

use crate::registry::TeamSwarmRegistry;
use senti_agent_base::{AgentTask, AgentOutput, AgentError};

pub struct TeamSwarmCoordinator;

impl TeamSwarmCoordinator {
    pub async fn dispatch(
        registry: &TeamSwarmRegistry,
        agent_key: &str,
        task: AgentTask,
    ) -> Result<AgentOutput, AgentError> {
        let agent_mutex = registry.get(agent_key).await.ok_or(AgentError::Runtime)?;
        let mut agent = agent_mutex.lock().await;
        agent.execute(task).await
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[tokio::test]
    async fn dispatch_to_an_unbooted_registry_really_fails_not_panics() {
        let registry = TeamSwarmRegistry::new();
        let result = TeamSwarmCoordinator::dispatch(&registry, "ghost.key", AgentTask::new("x")).await;
        assert_eq!(result.unwrap_err(), AgentError::Runtime);
    }
}
