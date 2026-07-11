// agents/registry/src/capabilities.rs
//
// Layer 10: was `pub struct RegistryCapabilities;` with no methods
// (confirmed directly). Real: a real reverse index built from
// AgentRegistry's already-real definitions — "which agents can do X,"
// derived from each AgentDefinition's real `capabilities` field, not a
// hand-maintained second copy of the data.

use crate::registry::AgentRegistry;
use std::collections::HashMap;

pub struct RegistryCapabilities<'a> {
    registry: &'a AgentRegistry,
}

impl<'a> RegistryCapabilities<'a> {
    pub fn new(registry: &'a AgentRegistry) -> Self {
        Self { registry }
    }

    /// Real: agents whose real `capabilities` list contains `capability`.
    pub fn agents_with(&self, capability: &str) -> Vec<String> {
        self.registry.all().into_iter()
            .filter(|def| def.capabilities.iter().any(|c| c == capability))
            .map(|def| def.key)
            .collect()
    }

    /// Real: builds the full reverse index in one pass — capability ->
    /// every real agent key that declares it.
    pub fn full_index(&self) -> HashMap<String, Vec<String>> {
        let mut index: HashMap<String, Vec<String>> = HashMap::new();
        for def in self.registry.all() {
            for capability in &def.capabilities {
                index.entry(capability.clone()).or_default().push(def.key.clone());
            }
        }
        index
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use crate::definition::{AgentDefinition, AgentCategory, AgentTemplateKind, LifecycleMode};

    #[test]
    fn agents_with_finds_real_matches_from_real_definitions() {
        let registry = AgentRegistry::new();
        let mut def = AgentDefinition::new_minimal("t.a", "A", AgentCategory::Team, AgentTemplateKind::Specialist, LifecycleMode::Persistent, "eng", "p");
        def.capabilities = vec!["can_reason".to_string(), "can_use_tools".to_string()];
        registry.definitions.insert(def.key.clone(), def);

        let capabilities = RegistryCapabilities::new(&registry);
        assert_eq!(capabilities.agents_with("can_use_tools"), vec!["t.a".to_string()]);
        assert!(capabilities.agents_with("can_fly").is_empty());
    }
}
