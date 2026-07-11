// swarms/platform_swarm/src/loader.rs
// Identical boot pattern for Platform agents — also persistent, resident
// for the process lifetime. Platform agents run the platform itself
// (mission planning, memory fabric, governance, etc.)

use senti_agent_registry::{AgentRegistry, definition::AgentCategory};
use senti_agent_registry::hydrator::AgentHydrator;
use std::sync::Arc;
use dashmap::DashMap;
use anyhow::Result;
use tracing::{info, warn};

pub struct PlatformSwarm {
    pub agents: DashMap<String, Arc<tokio::sync::Mutex<Box<dyn senti_agent_base::BaseAgent + Send + Sync>>>>,
}

impl PlatformSwarm {
    pub async fn boot(registry: &AgentRegistry) -> Result<Self> {
        let swarm = Self { agents: DashMap::new() };
        let defs  = registry.list_by_category(AgentCategory::Platform);
        info!("PlatformSwarm booting {} agents", defs.len());

        for def in defs {
            let system_prompt = senti_agent_registry::prompt_resolver::PromptResolver::synthesize(&def);
            let llm = Arc::new(senti_agent_base::execution::NoopLlm);
            let tools = Arc::new(senti_agent_base::execution::NoopTools);
            match AgentHydrator::hydrate(&def, system_prompt, None, None, llm, tools) {
                Ok(mut agent) => {
                    agent.initialize().await?;
                    swarm.agents.insert(def.key.clone(), Arc::new(tokio::sync::Mutex::new(agent)));
                }
                Err(e) => warn!("Failed to hydrate platform agent {}: {:?}", def.key, e),
            }
        }
        info!("PlatformSwarm boot complete: {} agents resident", swarm.agents.len());
        Ok(swarm)
    }

    pub fn get(&self, key: &str) -> Option<Arc<tokio::sync::Mutex<Box<dyn senti_agent_base::BaseAgent + Send + Sync>>>> {
        self.agents.get(key).map(|e| e.clone())
    }
}
