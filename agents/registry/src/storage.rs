// agents/registry/src/storage.rs
//
// Layer 10: was `pub struct RegistryStorage;` with no methods
// (confirmed directly). Real: serializes the real registry's real
// definitions to JSON — an export surface, same honest scope note as
// agents/monitoring::storage from this same pass (no DB dependency in
// this crate by design; actual persistence is a higher-level crate's
// job).

use crate::registry::AgentRegistry;

pub struct RegistryStorage<'a> {
    registry: &'a AgentRegistry,
}

impl<'a> RegistryStorage<'a> {
    pub fn new(registry: &'a AgentRegistry) -> Self {
        Self { registry }
    }

    pub fn export_all_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(&self.registry.all())
    }

    pub fn export_one_json(&self, agent_key: &str) -> Option<Result<String, serde_json::Error>> {
        self.registry.get(agent_key).map(|def| serde_json::to_string(&def))
    }
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;
    use crate::definition::{AgentDefinition, AgentCategory, AgentTemplateKind, LifecycleMode};

    #[test]
    fn export_all_json_produces_real_valid_json() {
        let registry = AgentRegistry::new();
        let def = AgentDefinition::new_minimal("t.a", "A", AgentCategory::Team, AgentTemplateKind::Specialist, LifecycleMode::Persistent, "eng", "p");
        registry.definitions.insert(def.key.clone(), def);
        let storage = RegistryStorage::new(&registry);
        let json = storage.export_all_json().unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert!(parsed.is_array());
        assert_eq!(parsed.as_array().unwrap().len(), 1);
    }
}
