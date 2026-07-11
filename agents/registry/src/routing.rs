// agents/registry/src/routing.rs
//
// Layer 10: was `pub struct RegistryRouter;` with no methods (confirmed
// directly). Real: composes search.rs's real ranked text search with
// matching.rs's real eligibility filter — "given this free-text
// request, which real, eligible agent should handle it" — the actual
// routing decision core/api/src/agent_invocation.rs's caller would need
// before this crate had one built at all.

use crate::registry::AgentRegistry;
use crate::search::RegistrySearchEngine;
use crate::matching::CapabilityMatcher;

pub struct RegistryRouter<'a> {
    registry: &'a AgentRegistry,
}

impl<'a> RegistryRouter<'a> {
    pub fn new(registry: &'a AgentRegistry) -> Self {
        Self { registry }
    }

    /// Real: the best real search match that's also really eligible
    /// (active + capability + tier) for this caller — None if nothing
    /// real qualifies, an honest "no agent for this" rather than
    /// routing to an arbitrary fallback.
    pub fn route(&self, request_text: &str, required_capability: &str, caller_tier: &str) -> Option<String> {
        let search = RegistrySearchEngine::new(self.registry);
        let matcher = CapabilityMatcher::new(self.registry);
        let eligible = matcher.find_eligible(required_capability, caller_tier);

        search.search(request_text).into_iter()
            .map(|def| def.key)
            .find(|key| eligible.contains(key))
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use crate::definition::{AgentDefinition, AgentCategory, AgentTemplateKind, LifecycleMode};

    #[test]
    fn route_picks_a_real_search_match_that_is_also_really_eligible() {
        let registry = AgentRegistry::new();
        let mut def = AgentDefinition::new_minimal("tax.vat", "VAT Agent", AgentCategory::Customer, AgentTemplateKind::Specialist, LifecycleMode::MissionBased, "tax", "Handle value added tax");
        def.capabilities = vec!["can_calculate".to_string()];
        registry.definitions.insert(def.key.clone(), def);

        let router = RegistryRouter::new(&registry);
        let routed = router.route("what is my vat", "can_calculate", "personal");
        assert_eq!(routed, Some("tax.vat".to_string()));
    }

    #[test]
    fn route_returns_honest_none_when_nothing_real_qualifies() {
        let registry = AgentRegistry::new();
        let router = RegistryRouter::new(&registry);
        assert_eq!(router.route("anything", "can_fly", "personal"), None);
    }
}
