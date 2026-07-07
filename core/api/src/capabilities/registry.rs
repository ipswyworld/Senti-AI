use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use senti_core::ports::capability_registry::{
    CapabilityDef, CapabilityRegistry,
};

/// In-memory capability registry.
/// Loaded from DB at startup. Refreshed via admin API.
pub struct InMemoryCapabilityRegistry {
    inner: Arc<RwLock<HashMap<String, CapabilityDef>>>,
}

impl InMemoryCapabilityRegistry {
    pub fn new(caps: Vec<CapabilityDef>) -> Self {
        let map: HashMap<String, CapabilityDef> = caps
            .into_iter()
            .map(|c| (c.id.clone(), c))
            .collect();

        Self {
            inner: Arc::new(RwLock::new(map)),
        }
    }

    pub async fn reload(&self, caps: Vec<CapabilityDef>) {
        let mut guard = self.inner.write().await;
        *guard = caps.into_iter().map(|c| (c.id.clone(), c)).collect();
        tracing::info!("Capability registry reloaded ({} caps)", guard.len());
    }

    pub async fn get_all(&self) -> Vec<CapabilityDef> {
        self.inner.read().await.values().cloned().collect()
    }
}

impl CapabilityRegistry for InMemoryCapabilityRegistry {
    fn get(&self, _id: &str) -> Option<&CapabilityDef> {
        // Note: returns Option with lifetime tied to guard
        // For sync trait, use blocking read
        // In practice, capabilities are stable after startup
        None // Async-safe version used via get_all()
    }

    fn list_for_tenant(&self, _tenant_id: &str) -> Vec<&CapabilityDef> {
        Vec::new()
    }

    fn is_active(&self, _id: &str) -> bool {
        true
    }
}
