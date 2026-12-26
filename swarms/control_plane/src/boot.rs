// swarms/control_plane/src/boot.rs
// Single source of truth for how everything syncs at startup.

use senti_agent_registry::{AgentRegistry, definition_loader::DefinitionLoader};
use senti_team_swarms::loader::TeamSwarm;
use senti_platform_swarms::loader::PlatformSwarm;
use senti_customer_swarms::builder::{CustomerSwarmBuilder, CustomerSwarmInstance};
use std::path::Path;
use anyhow::Result;
use tracing::info;
use dashmap::DashMap;
use uuid::Uuid;

pub struct SentiAgentSystem {
    pub registry:               AgentRegistry,
    pub team_swarm:             TeamSwarm,
    pub platform_swarm:         PlatformSwarm,
    pub active_customer_swarms: DashMap<Uuid, CustomerSwarmInstance>,
}

impl SentiAgentSystem {
    /// Called once from main.rs at control-plane startup.
    pub async fn boot(agents_dir: &Path) -> Result<Self> {
        // 1. Load static definitions from TOML into the registry.
        let definitions = DefinitionLoader::load_all(agents_dir)?;
        let registry     = AgentRegistry::from_definitions(definitions);
        info!("AgentRegistry loaded {} agent definitions", registry.len());

        // 2. Team + Platform swarms record their definitions; each agent is hydrated on first use (W23).
        let team_swarm     = TeamSwarm::boot(&registry).await?;
        let platform_swarm = PlatformSwarm::boot(&registry).await?;

        // 3. Customer swarm is NOT booted here — it is built per-mission via
        //    CustomerSwarmBuilder, invoked from the Mission Engine at dispatch time.

        Ok(Self {
            registry,
            team_swarm,
            platform_swarm,
            active_customer_swarms: DashMap::new(),
        })
    }

    /// Entry point used by Mission Engine when a customer mission arrives.
    pub async fn spawn_customer_mission(
        &self,
        mission_id:    Uuid,
        tenant_id:     &str,
        tenant_tier:   &str,
        required_keys: &[String],
    ) -> Result<CustomerSwarmInstance> {
        let builder = CustomerSwarmBuilder::new(&self.registry);
        builder.spawn_for_mission(mission_id, tenant_id, tenant_tier, required_keys).await
    }

    pub async fn spawn_customer_mission_tracked(
        &self,
        mission_id:    Uuid,
        tenant_id:     &str,
        tenant_tier:   &str,
        required_keys: &[String],
    ) -> Result<()> {
        let instance = self.spawn_customer_mission(mission_id, tenant_id, tenant_tier, required_keys).await?;
        self.active_customer_swarms.insert(mission_id, instance);
        Ok(())
    }
}
