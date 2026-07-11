// swarms/customer_swarm/src/builder.rs
// Customer Swarm is MISSION-BASED — agents are hydrated on demand when
// Swarm Coordinator dispatches a mission, and torn down after mission
// completion (unless the mission explicitly requests a persistent hold).

use senti_agent_registry::{AgentRegistry, definition::AgentCategory};
use senti_agent_registry::hydrator::AgentHydrator;
use std::sync::Arc;
use uuid::Uuid;
use dashmap::DashMap;
use anyhow::{Result, bail};
use tracing::{info, warn};

pub struct CustomerSwarmBuilder<'a> {
    registry: &'a AgentRegistry,
}

pub struct CustomerSwarmInstance {
    pub mission_id: Uuid,
    pub tenant_id:  String,
    pub agents: DashMap<String, Arc<tokio::sync::Mutex<Box<dyn senti_agent_base::BaseAgent + Send + Sync>>>>,
}

impl<'a> CustomerSwarmBuilder<'a> {
    pub fn new(registry: &'a AgentRegistry) -> Self {
        Self { registry }
    }

    /// Spins up only the agent keys required for this specific mission.
    /// `required_keys` comes from the Mission Engine's decomposition step
    /// (e.g. ["tax.vat", "tax.paye", "accounting.bookkeeping"]).
    pub async fn spawn_for_mission(
        &self,
        mission_id:     Uuid,
        tenant_id:      &str,
        tenant_tier:    &str,
        required_keys:  &[String],
    ) -> Result<CustomerSwarmInstance> {
        let instance = CustomerSwarmInstance {
            mission_id,
            tenant_id: tenant_id.to_string(),
            agents: DashMap::new(),
        };

        for key in required_keys {
            let def = match self.registry.get(key) {
                Some(d) if d.category == AgentCategory::Customer => d,
                Some(_) => bail!("Agent {} is not a Customer agent", key),
                None => bail!("Agent {} not found in registry", key),
            };

            // Tier gate — institutional-only agents refuse lower tiers
            if let Some(required_tier) = &def.permissions.tier_required {
                if !tier_satisfies(tenant_tier, required_tier) {
                    warn!(
                        "Skipping {} for tenant {}: requires tier {}, tenant has {}",
                        key, tenant_id, required_tier, tenant_tier
                    );
                    continue;
                }
            }

            let system_prompt = senti_agent_registry::prompt_resolver::PromptResolver::synthesize(&def);
            let llm = Arc::new(senti_agent_base::execution::NoopLlm);
            let tools = Arc::new(senti_agent_base::execution::NoopTools);
            let mut agent = AgentHydrator::hydrate(&def, system_prompt, Some(tenant_id), None, llm, tools)?;
            agent.initialize().await?;
            instance.agents.insert(key.clone(), Arc::new(tokio::sync::Mutex::new(agent)));
        }

        info!(
            "CustomerSwarm spawned for mission {} (tenant {}): {} agents",
            mission_id, tenant_id, instance.agents.len()
        );
        Ok(instance)
    }

    pub async fn teardown(instance: CustomerSwarmInstance) -> Result<()> {
        let agents: Vec<_> = instance.agents.iter().map(|e| e.value().clone()).collect();
        for agent_mutex in agents {
            let mut agent = agent_mutex.lock().await;
            agent.shutdown().await?;
        }
        info!("CustomerSwarm for mission {} torn down", instance.mission_id);
        Ok(())
    }
}

fn tier_satisfies(tenant_tier: &str, required: &str) -> bool {
    let rank = |t: &str| match t {
        "personal"      => 0,
        "business"      => 1,
        "institutional" => 2,
        "internal"      => 3,
        _ => 0,
    };
    rank(tenant_tier) >= rank(required)
}
