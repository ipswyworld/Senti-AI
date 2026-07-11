// agents/registry/src/metrics.rs
//
// Layer 10: was `pub struct RegistryMetrics;` with no methods
// (confirmed directly). Real: fleet-composition metrics derived
// directly from AgentRegistry's real definitions — reuses the already-
// real count_by_category rather than re-deriving it.

use crate::registry::AgentRegistry;
use crate::definition::AgentCategory;
use std::collections::HashMap;

pub struct RegistryMetrics<'a> {
    registry: &'a AgentRegistry,
}

impl<'a> RegistryMetrics<'a> {
    pub fn new(registry: &'a AgentRegistry) -> Self {
        Self { registry }
    }

    pub fn total_agents(&self) -> usize {
        self.registry.len()
    }

    pub fn by_category(&self) -> HashMap<&'static str, usize> {
        HashMap::from([
            ("customer", self.registry.count_by_category(AgentCategory::Customer)),
            ("team", self.registry.count_by_category(AgentCategory::Team)),
            ("platform", self.registry.count_by_category(AgentCategory::Platform)),
        ])
    }

    pub fn active_ratio(&self) -> f64 {
        let total = self.registry.len();
        if total == 0 { return 0.0; }
        let active = self.registry.all().iter().filter(|d| d.is_active).count();
        active as f64 / total as f64
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use crate::definition::{AgentDefinition, AgentTemplateKind, LifecycleMode};

    #[test]
    fn by_category_reflects_real_registered_definitions() {
        let registry = AgentRegistry::new();
        let def = AgentDefinition::new_minimal("t.a", "A", AgentCategory::Team, AgentTemplateKind::Specialist, LifecycleMode::Persistent, "eng", "p");
        registry.definitions.insert(def.key.clone(), def);
        let metrics = RegistryMetrics::new(&registry);
        assert_eq!(metrics.by_category()["team"], 1);
        assert_eq!(metrics.active_ratio(), 1.0);
    }
}
