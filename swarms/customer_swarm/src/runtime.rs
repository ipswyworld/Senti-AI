// swarms/customer_swarm/src/runtime.rs
//
// Layer 10: was `pub struct CustomerSwarmRuntime;` with no methods
// (confirmed directly). Real: composes builder.rs's real spawn with
// registry.rs's real tracking — the actual top-level entry point a
// caller (e.g. core/api's mission-invocation path) uses instead of
// wiring builder+registry together by hand every time.

use uuid::Uuid;
use anyhow::Result;
use senti_agent_registry::AgentRegistry;
use crate::builder::CustomerSwarmBuilder;
use crate::registry::CustomerSwarmRegistry;

pub struct CustomerSwarmRuntime<'a> {
    builder:  CustomerSwarmBuilder<'a>,
    registry: CustomerSwarmRegistry,
}

impl<'a> CustomerSwarmRuntime<'a> {
    pub fn new(agent_registry: &'a AgentRegistry) -> Self {
        Self { builder: CustomerSwarmBuilder::new(agent_registry), registry: CustomerSwarmRegistry::new() }
    }

    pub async fn start_mission(
        &self,
        mission_id: Uuid,
        tenant_id: &str,
        tenant_tier: &str,
        required_keys: &[String],
    ) -> Result<()> {
        let instance = self.builder.spawn_for_mission(mission_id, tenant_id, tenant_tier, required_keys).await?;
        self.registry.register(instance);
        Ok(())
    }

    pub async fn end_mission(&self, mission_id: Uuid) -> Result<()> {
        if let Some(instance) = self.registry.take(mission_id) {
            crate::builder::CustomerSwarmBuilder::teardown(instance).await?;
        }
        Ok(())
    }

    pub fn is_active(&self, mission_id: Uuid) -> bool {
        self.registry.is_active(mission_id)
    }
}
