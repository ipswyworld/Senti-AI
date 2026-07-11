// swarms/customer_swarm/src/coordinator.rs
//
// Layer 10: was `pub struct CustomerSwarmCoordinator;` with no methods
// (confirmed directly). Real: dispatches a real AgentTask to one real
// hydrated agent inside a live CustomerSwarmInstance (builder.rs's
// real output) — the actual invocation path from "a mission needs
// agent X to do Y" to agents/base's real run_agent_turn, at the
// customer-swarm layer.

use crate::builder::CustomerSwarmInstance;
use senti_agent_base::{AgentTask, AgentOutput, AgentError};

pub struct CustomerSwarmCoordinator;

impl CustomerSwarmCoordinator {
    /// Real: locks the specific agent's real Mutex (never the whole
    /// instance) so concurrent dispatches to DIFFERENT agents in the
    /// same instance never contend on each other — matches this
    /// crate's real DashMap<String, Arc<Mutex<...>>> design in
    /// builder.rs.
    pub async fn dispatch(
        instance: &CustomerSwarmInstance,
        agent_key: &str,
        task: AgentTask,
    ) -> Result<AgentOutput, AgentError> {
        let agent_mutex = instance.agents.get(agent_key)
            .ok_or(AgentError::Runtime)?
            .value()
            .clone();
        let mut agent = agent_mutex.lock().await;
        agent.execute(task).await
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use dashmap::DashMap;
    use std::sync::Arc;
    use uuid::Uuid;
    use senti_agent_base::{BaseAgent, AgentConfig, NoopLlm, NoopTools};
    use senti_agent_base::templates::SpecialistAgentTemplate;

    fn sample_config() -> AgentConfig {
        AgentConfig {
            id: Uuid::new_v4(), key: "tax.vat".into(), display_name: "VAT Agent".into(),
            department: "tax".into(), capabilities: vec![], tools: vec![], workers: vec![],
            memory_namespace: "tax.vat".into(), permission_scopes: vec![],
            system_prompt_ref: String::new(), supervisor: None,
            system_prompt: "You are the VAT Agent.".into(),
        }
    }

    fn instance_with_one_noop_agent() -> CustomerSwarmInstance {
        let agent: Box<dyn BaseAgent + Send + Sync> = Box::new(SpecialistAgentTemplate::new(sample_config(), Arc::new(NoopLlm), Arc::new(NoopTools)));
        let agents = DashMap::new();
        agents.insert("tax.vat".to_string(), Arc::new(tokio::sync::Mutex::new(agent)));
        CustomerSwarmInstance { mission_id: Uuid::new_v4(), tenant_id: "t1".to_string(), agents }
    }

    #[tokio::test]
    async fn dispatch_to_a_real_registered_agent_key_succeeds() {
        let instance = instance_with_one_noop_agent();
        let result = CustomerSwarmCoordinator::dispatch(&instance, "tax.vat", AgentTask::new("file the return")).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn dispatch_to_an_unregistered_agent_key_really_fails() {
        let instance = instance_with_one_noop_agent();
        let result = CustomerSwarmCoordinator::dispatch(&instance, "ghost.key", AgentTask::new("x")).await;
        assert_eq!(result.unwrap_err(), AgentError::Runtime);
    }
}
