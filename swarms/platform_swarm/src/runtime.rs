// swarms/platform_swarm/src/runtime.rs
//
// Layer 10: was `pub struct PlatformSwarmRuntime;` with no methods
// (confirmed directly). Real: the top-level entry point wrapping
// registry.rs's real boot-once registry — what a process's real
// startup path calls instead of reaching into registry.rs directly.

use anyhow::Result;
use senti_agent_registry::AgentRegistry;
use crate::registry::PlatformSwarmRegistry;

pub struct PlatformSwarmRuntime {
    pub registry: PlatformSwarmRegistry,
}

impl Default for PlatformSwarmRuntime {
    fn default() -> Self { Self::new() }
}

impl PlatformSwarmRuntime {
    pub fn new() -> Self {
        Self { registry: PlatformSwarmRegistry::new() }
    }

    pub async fn start(&self, agent_registry: &AgentRegistry) -> Result<()> {
        self.registry.boot(agent_registry).await
    }

    pub async fn is_running(&self) -> bool {
        self.registry.is_booted().await
    }
}
