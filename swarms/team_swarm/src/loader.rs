// swarms/team_swarm/src/loader.rs
//
// W23 (owner decision 2026-12-05): team agents are NOT hydrated at boot any more. The control plane used to build
// all of them at startup with a no-op model and no-op tools and keep them resident for the process lifetime: about
// 200 objects that nothing called. Boot now records the definitions only; an agent is hydrated the first time it is
// asked for (`get_or_hydrate`) and then cached, so memory and start-up time follow what is actually used.

use senti_agent_registry::{AgentRegistry, definition::{AgentCategory, AgentDefinition}};
use senti_agent_registry::hydrator::AgentHydrator;
use std::sync::Arc;
use dashmap::DashMap;
use anyhow::Result;
use tracing::{info, warn};

pub type AgentHandle = Arc<tokio::sync::Mutex<Box<dyn senti_agent_base::BaseAgent + Send + Sync>>>;

pub struct TeamSwarm {
    /// Agents hydrated so far (on first use).
    pub agents: DashMap<String, AgentHandle>,
    /// Every active team definition known at boot; hydrated on demand.
    pub definitions: DashMap<String, AgentDefinition>,
}

impl TeamSwarm {
    /// Records every active Team definition from the registry, without hydrating any of them. Called once during
    /// control-plane startup, after DefinitionLoader::load_all() has populated the registry.
    pub async fn boot(registry: &AgentRegistry) -> Result<Self> {
        let swarm = Self { agents: DashMap::new(), definitions: DashMap::new() };
        for def in registry.list_by_category(AgentCategory::Team) {
            if def.is_active {
                swarm.definitions.insert(def.key.clone(), def);
            }
        }
        info!("TeamSwarm ready: {} agents known, hydrated on first use", swarm.definitions.len());
        Ok(swarm)
    }

    /// An agent that has already been hydrated (no side effects).
    pub fn get(&self, key: &str) -> Option<AgentHandle> {
        self.agents.get(key).map(|e| e.clone())
    }

    /// True when `key` is a team agent this swarm can hydrate.
    pub fn knows(&self, key: &str) -> bool {
        self.definitions.contains_key(key)
    }

    /// The agent, hydrating and initialising it on first use. None when `key` is not a known team agent.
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
                // Two first requests can race: keep whichever landed first so every caller shares one instance.
                let handle = self.agents.entry(def.key.clone())
                    .or_insert_with(|| Arc::new(tokio::sync::Mutex::new(agent)))
                    .clone();
                Ok(Some(handle))
            }
            Err(e) => {
                warn!("Failed to hydrate team agent {}: {:?}", def.key, e);
                Ok(None)
            }
        }
    }
}
