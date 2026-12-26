// swarms/platform_swarm/src/loader.rs
//
// W23 (owner decision 2026-12-05): same as the team swarm. Platform agents are no longer hydrated at boot with a
// no-op model and kept resident; boot records the definitions and an agent is hydrated on first use, then cached.

use senti_agent_registry::{AgentRegistry, definition::{AgentCategory, AgentDefinition}};
use senti_agent_registry::hydrator::AgentHydrator;
use std::sync::Arc;
use dashmap::DashMap;
use anyhow::Result;
use tracing::{info, warn};

pub type AgentHandle = Arc<tokio::sync::Mutex<Box<dyn senti_agent_base::BaseAgent + Send + Sync>>>;

pub struct PlatformSwarm {
    /// Agents hydrated so far (on first use).
    pub agents: DashMap<String, AgentHandle>,
    /// Every active platform definition known at boot; hydrated on demand.
    pub definitions: DashMap<String, AgentDefinition>,
}

impl PlatformSwarm {
    pub async fn boot(registry: &AgentRegistry) -> Result<Self> {
        let swarm = Self { agents: DashMap::new(), definitions: DashMap::new() };
        for def in registry.list_by_category(AgentCategory::Platform) {
            if def.is_active {
                swarm.definitions.insert(def.key.clone(), def);
            }
        }
        info!("PlatformSwarm ready: {} agents known, hydrated on first use", swarm.definitions.len());
        Ok(swarm)
    }

    /// An agent that has already been hydrated (no side effects).
    pub fn get(&self, key: &str) -> Option<AgentHandle> {
        self.agents.get(key).map(|e| e.clone())
    }

    /// True when `key` is a platform agent this swarm can hydrate.
    pub fn knows(&self, key: &str) -> bool {
        self.definitions.contains_key(key)
    }

    /// The agent, hydrating and initialising it on first use. None when `key` is not a known platform agent.
    pub async fn get_or_hydrate(&self, key: &str) -> Result<Option<AgentHandle>> {
        if let Some(handle) = self.get(key) {
            return Ok(Some(handle));
        }
        let Some(def) = self.definitions.get(key).map(|d| d.clone()) else { return Ok(None) };
        let system_prompt = senti_agent_registry::prompt_resolver::PromptResolver::synthesize(&def);
        let llm = Arc::new(senti_agent_base::execution::NoopLlm);
        let tools = Arc::new(senti_agent_base::execution::NoopTools);
        match AgentHydrator::hydrate(&def, system_prompt, None, None, llm, tools) {
            Ok(mut agent) => {
                agent.initialize().await?;
                let handle = self.agents.entry(def.key.clone())
                    .or_insert_with(|| Arc::new(tokio::sync::Mutex::new(agent)))
                    .clone();
                Ok(Some(handle))
            }
            Err(e) => {
                warn!("Failed to hydrate platform agent {}: {:?}", def.key, e);
                Ok(None)
            }
        }
    }
}
