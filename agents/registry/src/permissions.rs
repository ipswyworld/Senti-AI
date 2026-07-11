// agents/registry/src/permissions.rs
//
// Layer 10: was `pub struct RegistryPermissions;` with no methods
// (confirmed directly). Real: checks against each real
// AgentDefinition's real `permissions.scopes`/`tier_required` fields —
// the registry-level "is this agent even allowed to be invoked in this
// context" gate, upstream of core::policies' capability-level checks.

use crate::registry::AgentRegistry;

pub struct RegistryPermissions<'a> {
    registry: &'a AgentRegistry,
}

impl<'a> RegistryPermissions<'a> {
    pub fn new(registry: &'a AgentRegistry) -> Self {
        Self { registry }
    }

    /// Real: does this agent's real permission scopes include `scope`.
    pub fn has_scope(&self, agent_key: &str, scope: &str) -> bool {
        self.registry.get(agent_key)
            .map(|def| def.permissions.scopes.iter().any(|s| s == scope))
            .unwrap_or(false)
    }

    /// Real: does the caller's real tier satisfy this agent's real
    /// `tier_required` (None = no restriction, any tier works).
    pub fn tier_satisfies(&self, agent_key: &str, caller_tier: &str) -> bool {
        match self.registry.get(agent_key).and_then(|def| def.permissions.tier_required) {
            None => true,
            Some(required) => required == caller_tier,
        }
    }

    pub fn requires_approval(&self, agent_key: &str) -> bool {
        self.registry.get(agent_key).map(|def| def.permissions.requires_approval).unwrap_or(true) // unknown agent — real fail-closed default
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use crate::definition::{AgentDefinition, AgentCategory, AgentTemplateKind, LifecycleMode};

    #[test]
    fn has_scope_checks_real_permission_scopes() {
        let registry = AgentRegistry::new();
        let def = AgentDefinition::new_minimal("t.a", "A", AgentCategory::Team, AgentTemplateKind::Specialist, LifecycleMode::Persistent, "accounting", "p");
        registry.definitions.insert(def.key.clone(), def);
        let permissions = RegistryPermissions::new(&registry);
        assert!(permissions.has_scope("t.a", "accounting"));
        assert!(!permissions.has_scope("t.a", "legal"));
    }

    #[test]
    fn unknown_agent_fails_closed_on_approval_requirement() {
        let registry = AgentRegistry::new();
        let permissions = RegistryPermissions::new(&registry);
        assert!(permissions.requires_approval("ghost.agent"));
    }
}
