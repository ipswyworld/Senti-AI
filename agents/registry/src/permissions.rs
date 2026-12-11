// agents/registry/src/permissions.rs
//
// Layer 10: was `pub struct RegistryPermissions;` with no methods
// (confirmed directly). Real: checks against each real
// AgentDefinition's real `permissions.scopes`/`tier_required` fields —
// the registry-level "is this agent even allowed to be invoked in this
// context" gate, upstream of core::policies' capability-level checks.

use crate::registry::AgentRegistry;

/// Customer tiers in increasing order of access. `internal` (Senti's own team/platform agents) is
/// deliberately NOT in this list: no customer tier, at any level, satisfies it.
const CUSTOMER_TIER_ORDER: [&str; 3] = ["personal", "business", "institutional"];

fn customer_tier_rank(tier: &str) -> Option<usize> {
    CUSTOMER_TIER_ORDER.iter().position(|t| *t == tier)
}

/// May a caller whose JWT `tier` is `caller_tier` invoke an agent whose `tier_required` is `required`?
///
/// Agent fleet audit W21 (AGENT_FLEET_AUDIT_2026-09-14.md 3.19): `invoke_agent` authenticated the
/// caller but never compared tiers, so any personal-tier user could invoke all 207 `internal`
/// agents (team.cfo, team.ciso, team.superadmin).
///
/// Rules:
/// - `staff` callers may invoke any agent.
/// - Customers may invoke agents at or below their own tier (institutional > business > personal).
///   Note this is a hierarchy, unlike `tier_satisfies` (exact match, used by routing).
/// - `internal` agents are staff-only.
/// - `None` = the agent declares no restriction.
/// - An unrecognised required tier, or an unrecognised caller tier against a restricted agent, is
///   denied (fail closed): a typo in a TOML must lock the agent, never open it.
pub fn caller_may_invoke(required: Option<&str>, caller_tier: &str) -> bool {
    if caller_tier == "staff" {
        return true;
    }
    let Some(required) = required else { return true };
    match (customer_tier_rank(required), customer_tier_rank(caller_tier)) {
        (Some(need), Some(have)) => have >= need,
        _ => false,
    }
}

/// W21 (owner decision 2026-12-10): `internal` agents (Senti's own team/platform agents) run only on
/// the internal route, `/internal/v2/agents/:key/invoke`, authenticated by a service-account key.
/// The public route refuses them for every caller, staff included.
pub fn is_internal_agent(required: Option<&str>) -> bool {
    required == Some("internal")
}

/// The service-account scope that unlocks the internal invoke route at all.
pub const INTERNAL_INVOKE_SCOPE: &str = "agents:invoke_internal";

/// Prefix for the service-account scope matching each scope an agent declares in its TOML
/// (`[permissions] scopes`). `agent_scope:*` grants every agent scope.
pub const AGENT_SCOPE_PREFIX: &str = "agent_scope:";

/// Scope gate for a service account on the internal route: it needs `agents:invoke_internal` and
/// `agent_scope:<s>` for every scope `s` the agent declares. Returns the first missing scope, or
/// `None` when the account may invoke the agent.
pub fn service_scope_problem(agent_scopes: &[String], granted: &[String]) -> Option<String> {
    let has = |s: &str| granted.iter().any(|g| g == s);
    if !has(INTERNAL_INVOKE_SCOPE) {
        return Some(INTERNAL_INVOKE_SCOPE.to_string());
    }
    if has(&format!("{AGENT_SCOPE_PREFIX}*")) {
        return None;
    }
    agent_scopes.iter().map(|s| format!("{AGENT_SCOPE_PREFIX}{s}")).find(|s| !has(s))
}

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

    /// Hierarchical, staff-aware version of `tier_satisfies`: see `caller_may_invoke`.
    /// An unknown agent is denied (fail closed).
    pub fn caller_may_invoke(&self, agent_key: &str, caller_tier: &str) -> bool {
        match self.registry.get(agent_key) {
            Some(def) => caller_may_invoke(def.permissions.tier_required.as_deref(), caller_tier),
            None => false,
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
    fn only_the_internal_tier_is_internal_only() {
        assert!(is_internal_agent(Some("internal")));
        for t in [None, Some("personal"), Some("business"), Some("institutional"), Some("Internal"), Some("")] {
            assert!(!is_internal_agent(t), "{t:?}");
        }
    }

    #[test]
    fn service_scope_gate() {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        let agent = s(&["internal"]);
        // No route scope: refused, whatever else it holds.
        assert_eq!(service_scope_problem(&agent, &s(&["agent_scope:*", "ledger:post"])).as_deref(), Some(INTERNAL_INVOKE_SCOPE));
        // Route scope but not the agent's scope: refused, naming the missing one.
        assert_eq!(service_scope_problem(&agent, &s(&[INTERNAL_INVOKE_SCOPE])).as_deref(), Some("agent_scope:internal"));
        // A bare agent scope is not the namespaced one.
        assert_eq!(service_scope_problem(&agent, &s(&[INTERNAL_INVOKE_SCOPE, "internal"])).as_deref(), Some("agent_scope:internal"));
        // Both: allowed. Wildcard: allowed. Agent with no scopes: the route scope alone is enough.
        assert_eq!(service_scope_problem(&agent, &s(&[INTERNAL_INVOKE_SCOPE, "agent_scope:internal"])), None);
        assert_eq!(service_scope_problem(&s(&["internal", "finance"]), &s(&[INTERNAL_INVOKE_SCOPE, "agent_scope:*"])), None);
        assert_eq!(service_scope_problem(&[], &s(&[INTERNAL_INVOKE_SCOPE])), None);
        // Every declared scope is required, not just one.
        assert_eq!(service_scope_problem(&s(&["internal", "finance"]), &s(&[INTERNAL_INVOKE_SCOPE, "agent_scope:internal"])).as_deref(), Some("agent_scope:finance"));
    }

    #[test]
    fn has_scope_checks_real_permission_scopes() {
        let registry = AgentRegistry::new();
        let def = AgentDefinition::new_minimal("t.a", "A", AgentCategory::Team, AgentTemplateKind::Specialist, LifecycleMode::Persistent, "accounting", "p");
        registry.definitions.insert(def.key.clone(), def);
        let permissions = RegistryPermissions::new(&registry);
        assert!(permissions.has_scope("t.a", "accounting"));
        assert!(!permissions.has_scope("t.a", "legal"));
    }

    // Full truth table: rows are caller tiers, columns are the agent's tier_required.
    #[test]
    fn caller_may_invoke_truth_table() {
        //            required:  personal business institutional internal
        let table: [(&str, [bool; 4]); 4] = [
            ("personal",      [true,  false, false, false]),
            ("business",      [true,  true,  false, false]),
            ("institutional", [true,  true,  true,  false]),
            ("staff",         [true,  true,  true,  true ]),
        ];
        let required = ["personal", "business", "institutional", "internal"];
        for (caller, expected) in table {
            for (i, req) in required.iter().enumerate() {
                assert_eq!(
                    caller_may_invoke(Some(req), caller), expected[i],
                    "caller '{caller}' invoking an agent requiring '{req}'"
                );
            }
        }
    }

    #[test]
    fn no_customer_tier_can_ever_invoke_an_internal_agent() {
        for caller in ["personal", "business", "institutional"] {
            assert!(!caller_may_invoke(Some("internal"), caller), "{caller} must not reach internal agents");
        }
    }

    #[test]
    fn unrestricted_agent_allows_any_authenticated_caller() {
        assert!(caller_may_invoke(None, "personal"));
        assert!(caller_may_invoke(None, "staff"));
    }

    #[test]
    fn unrecognised_values_fail_closed() {
        // a typo in an agent TOML must lock the agent, not open it
        assert!(!caller_may_invoke(Some("Internal"), "personal"));
        assert!(!caller_may_invoke(Some("gold"), "institutional"));
        assert!(!caller_may_invoke(Some("personal"), "guest"));
        assert!(!caller_may_invoke(Some("personal"), ""));
        // but staff is never locked out by an unrecognised agent tier
        assert!(caller_may_invoke(Some("Internal"), "staff"));
    }

    #[test]
    fn method_checks_the_registered_agents_real_tier() {
        let registry = AgentRegistry::new();
        let mut internal = AgentDefinition::new_minimal("team.cfo", "CFO", AgentCategory::Team, AgentTemplateKind::Specialist, LifecycleMode::Persistent, "finance", "p");
        internal.permissions.tier_required = Some("internal".to_string());
        let mut personal = AgentDefinition::new_minimal("tax.vat", "VAT", AgentCategory::Customer, AgentTemplateKind::Specialist, LifecycleMode::Persistent, "tax", "p");
        personal.permissions.tier_required = Some("personal".to_string());
        registry.definitions.insert(internal.key.clone(), internal);
        registry.definitions.insert(personal.key.clone(), personal);

        let permissions = RegistryPermissions::new(&registry);
        assert!(!permissions.caller_may_invoke("team.cfo", "personal"));
        assert!(!permissions.caller_may_invoke("team.cfo", "institutional"));
        assert!(permissions.caller_may_invoke("team.cfo", "staff"));
        assert!(permissions.caller_may_invoke("tax.vat", "personal"));
        assert!(permissions.caller_may_invoke("tax.vat", "business"));
    }

    #[test]
    fn unknown_agent_is_denied() {
        let registry = AgentRegistry::new();
        assert!(!RegistryPermissions::new(&registry).caller_may_invoke("ghost.agent", "staff"));
    }

    #[test]
    fn unknown_agent_fails_closed_on_approval_requirement() {
        let registry = AgentRegistry::new();
        let permissions = RegistryPermissions::new(&registry);
        assert!(permissions.requires_approval("ghost.agent"));
    }
}
