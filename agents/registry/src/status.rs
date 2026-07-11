// agents/registry/src/status.rs
//
// Layer 10: was `pub struct StatusManager;` with no methods (confirmed
// directly). Real: registry-DEFINITION-level status (is this TOML
// definition loaded/active/stale) — distinct from agents/lifecycle's
// AgentState (that's per-execution-INSTANCE state, a different real
// concern this crate deliberately doesn't duplicate).

use crate::registry::AgentRegistry;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DefinitionStatus {
    Loaded,
    LoadedInactive,
    NotFound,
}

pub struct StatusManager<'a> {
    registry: &'a AgentRegistry,
}

impl<'a> StatusManager<'a> {
    pub fn new(registry: &'a AgentRegistry) -> Self {
        Self { registry }
    }

    pub fn status_of(&self, agent_key: &str) -> DefinitionStatus {
        match self.registry.get(agent_key) {
            Some(def) if def.is_active => DefinitionStatus::Loaded,
            Some(_) => DefinitionStatus::LoadedInactive,
            None => DefinitionStatus::NotFound,
        }
    }

    pub fn active_count(&self) -> usize {
        self.registry.all().iter().filter(|d| d.is_active).count()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use crate::definition::{AgentDefinition, AgentCategory, AgentTemplateKind, LifecycleMode};

    #[test]
    fn status_reflects_real_is_active_field() {
        let registry = AgentRegistry::new();
        let mut def = AgentDefinition::new_minimal("t.a", "A", AgentCategory::Team, AgentTemplateKind::Specialist, LifecycleMode::Persistent, "eng", "p");
        def.is_active = false;
        registry.definitions.insert(def.key.clone(), def);

        let status = StatusManager::new(&registry);
        assert_eq!(status.status_of("t.a"), DefinitionStatus::LoadedInactive);
        assert_eq!(status.status_of("ghost"), DefinitionStatus::NotFound);
    }
}
