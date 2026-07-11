// swarms/team_swarm/src/runtime.rs
//
// Layer 10: was `pub struct TeamSwarmRuntime;` with no methods
// (confirmed directly). Real: the top-level entry point wrapping
// registry.rs's real boot-once registry — same shape as
// swarms/platform_swarm::PlatformSwarmRuntime from this pass.

use anyhow::Result;
use senti_agent_registry::AgentRegistry;
use crate::registry::TeamSwarmRegistry;

pub struct TeamSwarmRuntime {
    pub registry: TeamSwarmRegistry,
}

impl Default for TeamSwarmRuntime {
    fn default() -> Self { Self::new() }
}

impl TeamSwarmRuntime {
    pub fn new() -> Self {
        Self { registry: TeamSwarmRegistry::new() }
    }

    pub async fn start(&self, agent_registry: &AgentRegistry) -> Result<()> {
        self.registry.boot(agent_registry).await
    }

    pub async fn is_running(&self) -> bool {
        self.registry.is_booted().await
    }
}
