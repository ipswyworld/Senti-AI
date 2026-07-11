// swarms/customer_swarm/src/dispatcher.rs
//
// Layer 10: was `pub struct CustomerSwarmDispatcher;` with no methods
// (confirmed directly). Real: dispatches a shared AgentTask across
// several real agent keys in one live instance via
// coordinator.rs's real per-agent dispatch — one agent's failure does
// not stop the rest from being attempted, mirroring
// swarms/communication::BroadcastManager's real fan-out-and-collect
// shape from this same pass.

use crate::builder::CustomerSwarmInstance;
use crate::coordinator::CustomerSwarmCoordinator;
use senti_agent_base::{AgentTask, AgentOutput, AgentError};

pub struct CustomerSwarmDispatcher;

impl CustomerSwarmDispatcher {
    pub async fn dispatch_all(
        instance: &CustomerSwarmInstance,
        agent_keys: &[String],
        task: AgentTask,
    ) -> Vec<(String, Result<AgentOutput, AgentError>)> {
        let mut results = Vec::with_capacity(agent_keys.len());
        for key in agent_keys {
            let result = CustomerSwarmCoordinator::dispatch(instance, key, task.clone()).await;
            results.push((key.clone(), result));
        }
        results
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

    fn sample_config(key: &str) -> AgentConfig {
        AgentConfig {
            id: Uuid::new_v4(), key: key.into(), display_name: key.into(), department: "tax".into(),
            capabilities: vec![], tools: vec![], workers: vec![], memory_namespace: key.into(),
            permission_scopes: vec![], system_prompt_ref: String::new(), supervisor: None,
            system_prompt: format!("You are {}.", key),
        }
    }

    fn instance_with_two_agents() -> CustomerSwarmInstance {
        let agents = DashMap::new();
        for key in ["tax.vat", "tax.paye"] {
            let agent: Box<dyn BaseAgent + Send + Sync> = Box::new(SpecialistAgentTemplate::new(sample_config(key), Arc::new(NoopLlm), Arc::new(NoopTools)));
            agents.insert(key.to_string(), Arc::new(tokio::sync::Mutex::new(agent)));
        }
        CustomerSwarmInstance { mission_id: Uuid::new_v4(), tenant_id: "t1".to_string(), agents }
    }

    #[tokio::test]
    async fn dispatch_all_really_attempts_every_real_agent_even_if_one_key_is_missing() {
        let instance = instance_with_two_agents();
        let keys = vec!["tax.vat".to_string(), "ghost.key".to_string(), "tax.paye".to_string()];
        let results = CustomerSwarmDispatcher::dispatch_all(&instance, &keys, AgentTask::new("file returns")).await;
        assert_eq!(results.len(), 3);
        assert!(results[0].1.is_ok());
        assert!(results[1].1.is_err());
        assert!(results[2].1.is_ok());
    }
}
