// swarms/team_swarm/src/loader.rs
// Team Swarm is PERSISTENT — all team agents hydrate at control-plane boot
// and stay resident for the lifetime of the process.

use senti_agent_registry::{AgentRegistry, definition::AgentCategory};
use senti_agent_registry::hydrator::AgentHydrator;
use std::sync::Arc;
use dashmap::DashMap;
use anyhow::Result;
use tracing::{info, warn};

pub struct TeamSwarm {
    pub agents: DashMap<String, Arc<tokio::sync::Mutex<Box<dyn senti_agent_base::BaseAgent + Send + Sync>>>>,
}

impl TeamSwarm {
    /// Boots every agent under category=Team from the registry.
    /// Called exactly once, during control-plane startup, after
    /// DefinitionLoader::load_all() has populated the registry.
    pub async fn boot(registry: &AgentRegistry) -> Result<Self> {
        let swarm = Self { agents: DashMap::new() };

        let defs = registry.list_by_category(AgentCategory::Team);
        info!("TeamSwarm booting {} agents", defs.len());

        for def in defs {
            let system_prompt = senti_agent_registry::prompt_resolver::PromptResolver::synthesize(&def);
            let llm = Arc::new(senti_agent_base::execution::NoopLlm);
            let tools = Arc::new(senti_agent_base::execution::NoopTools);
            match AgentHydrator::hydrate(&def, system_prompt, None, None, llm, tools) {
                Ok(mut agent) => {
                    agent.initialize().await?;
                    swarm.agents.insert(def.key.clone(), Arc::new(tokio::sync::Mutex::new(agent)));
                }
                Err(e) => warn!("Failed to hydrate team agent {}: {:?}", def.key, e),
            }
        }

        info!("TeamSwarm boot complete: {} agents resident", swarm.agents.len());
        Ok(swarm)
    }

    pub fn get(&self, key: &str) -> Option<Arc<tokio::sync::Mutex<Box<dyn senti_agent_base::BaseAgent + Send + Sync>>>> {
        self.agents.get(key).map(|e| e.clone())
    }
}
