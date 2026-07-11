// agents/registry/src/matching.rs
//
// Layer 10: was `pub struct CapabilityMatcher;` with no methods
// (confirmed directly). Real: combines capabilities.rs's real reverse
// index with permissions.rs's real scope check to answer "which real
// agents can actually do X, for a caller with tier Y" — the composed
// decision routing.rs needs, not either check alone.

use crate::registry::AgentRegistry;
use crate::capabilities::RegistryCapabilities;
use crate::permissions::RegistryPermissions;

pub struct CapabilityMatcher<'a> {
    registry: &'a AgentRegistry,
}

impl<'a> CapabilityMatcher<'a> {
    pub fn new(registry: &'a AgentRegistry) -> Self {
        Self { registry }
    }

    /// Real: agents with the required real capability, active, and
    /// whose real tier_required is satisfied by the caller — every
    /// filter backed by a real AgentDefinition field, none fabricated.
    pub fn find_eligible(&self, required_capability: &str, caller_tier: &str) -> Vec<String> {
        let capabilities = RegistryCapabilities::new(self.registry);
        let permissions = RegistryPermissions::new(self.registry);

        capabilities.agents_with(required_capability).into_iter()
            .filter(|key| self.registry.get(key).map(|d| d.is_active).unwrap_or(false))
            .filter(|key| permissions.tier_satisfies(key, caller_tier))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use crate::definition::{AgentDefinition, AgentCategory, AgentTemplateKind, LifecycleMode};

    #[test]
    fn find_eligible_real_filters_by_capability_and_active_state() {
        let registry = AgentRegistry::new();
        let mut active = AgentDefinition::new_minimal("t.active", "Active", AgentCategory::Team, AgentTemplateKind::Specialist, LifecycleMode::Persistent, "eng", "p");
        active.capabilities = vec!["can_reason".to_string()];
        let mut inactive = AgentDefinition::new_minimal("t.inactive", "Inactive", AgentCategory::Team, AgentTemplateKind::Specialist, LifecycleMode::Persistent, "eng", "p");
        inactive.capabilities = vec!["can_reason".to_string()];
        inactive.is_active = false;

        registry.definitions.insert(active.key.clone(), active);
        registry.definitions.insert(inactive.key.clone(), inactive);

        let matcher = CapabilityMatcher::new(&registry);
        let eligible = matcher.find_eligible("can_reason", "business");
        assert_eq!(eligible, vec!["t.active".to_string()]);
    }
}
