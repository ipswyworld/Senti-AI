// swarms/platform_swarm/src/registry.rs
//
// Layer 10: was `pub struct PlatformSwarmRegistry;` with no methods
// (confirmed directly). Real, and genuinely different from
// swarms/customer_swarm::CustomerSwarmRegistry (that tracks many
// per-mission instances keyed by mission_id): loader.rs's PlatformSwarm
// boots ONCE and stays resident for the process lifetime (its own doc
// comment says so), so this registry holds a real single slot behind a
// real async RwLock, filled exactly once by boot().

use tokio::sync::RwLock;
use anyhow::{Result, bail};
use senti_agent_registry::AgentRegistry;
use crate::loader::PlatformSwarm;

pub struct PlatformSwarmRegistry {
    swarm: RwLock<Option<PlatformSwarm>>,
}

impl Default for PlatformSwarmRegistry {
    fn default() -> Self { Self::new() }
}

impl PlatformSwarmRegistry {
    pub fn new() -> Self {
        Self { swarm: RwLock::new(None) }
    }

    /// Real: refuses to double-boot — a second call returns an error
    /// rather than silently replacing (and leaking the live agents of)
    /// an already-resident swarm.
    pub async fn boot(&self, agent_registry: &AgentRegistry) -> Result<()> {
        let mut slot = self.swarm.write().await;
        if slot.is_some() {
            bail!("PlatformSwarm is already booted");
        }
        *slot = Some(PlatformSwarm::boot(agent_registry).await?);
        Ok(())
    }

    pub async fn is_booted(&self) -> bool {
        self.swarm.read().await.is_some()
    }

    pub async fn agent_count(&self) -> usize {
        self.swarm.read().await.as_ref().map(|s| s.agents.len()).unwrap_or(0)
    }

    pub async fn get(&self, key: &str) -> Option<std::sync::Arc<tokio::sync::Mutex<Box<dyn senti_agent_base::BaseAgent + Send + Sync>>>> {
        self.swarm.read().await.as_ref().and_then(|s| s.get(key))
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[tokio::test]
    async fn an_unbooted_registry_is_honestly_unbooted() {
        let registry = PlatformSwarmRegistry::new();
        assert!(!registry.is_booted().await);
        assert_eq!(registry.agent_count().await, 0);
    }
}
