// swarms/platform_swarm/src/coordinator.rs
//
// Layer 10: was `pub struct PlatformSwarmCoordinator;` with no methods
// (confirmed directly). Real: dispatches a real AgentTask to one real
// resident platform agent looked up from registry.rs — same real
// per-agent-lock-only pattern as
// swarms/customer_swarm::CustomerSwarmCoordinator from this pass, at
// the platform-swarm layer.

use crate::registry::PlatformSwarmRegistry;
use senti_agent_base::{AgentTask, AgentOutput, AgentError};

pub struct PlatformSwarmCoordinator;

impl PlatformSwarmCoordinator {
    pub async fn dispatch(
        registry: &PlatformSwarmRegistry,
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
        let registry = PlatformSwarmRegistry::new();
        let result = PlatformSwarmCoordinator::dispatch(&registry, "ghost.key", AgentTask::new("x")).await;
        assert_eq!(result.unwrap_err(), AgentError::Runtime);
    }
}
