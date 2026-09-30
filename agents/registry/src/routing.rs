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
use crate::permissions::caller_may_invoke;
use std::collections::{HashMap, HashSet};

/// One ranked routing candidate.
#[derive(Debug, Clone, PartialEq)]
pub struct RouteCandidate {
    pub key: String,
    pub display_name: String,
    pub score: f32,
    /// The query words that matched this agent (already stemmed), for explaining the routing decision.
    pub matched: Vec<String>,
}

const STOPWORDS: &[&str] = &[
    "a", "an", "the", "i", "me", "my", "we", "our", "you", "your", "is", "are", "was", "be", "do", "does", "did",
    "how", "what", "when", "where", "why", "who", "which", "can", "could", "should", "would", "will", "to", "of",
    "for", "on", "in", "at", "by", "with", "and", "or", "it", "this", "that", "please", "help", "need", "want",
    "much", "many", "about", "from", "have", "has", "get", "tell", "show", "give",
];

/// Lowercase alphanumeric words, stopwords and 1-letter words dropped, plurals folded ("returns" -> "return").
pub fn route_tokens(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for w in text.to_lowercase().split(|c: char| !c.is_alphanumeric()) {
        if w.len() < 2 || STOPWORDS.contains(&w) {
            continue;
        }
        let stem = if w.len() > 3 && w.ends_with("ies") {
            format!("{}y", &w[..w.len() - 3])
        } else if w.len() > 3 && w.ends_with('s') && !w.ends_with("ss") {
            w[..w.len() - 1].to_string()
        } else {
            w.to_string()
        };
        if !out.contains(&stem) {
            out.push(stem);
        }
    }
    out
}

pub struct RegistryRouter<'a> {
    registry: &'a AgentRegistry,
}

impl<'a> RegistryRouter<'a> {
    pub fn new(registry: &'a AgentRegistry) -> Self {
        Self { registry }
    }

    /// Ranked candidates for a free-text request, for the caller's tier. Deterministic (ties break by key).
    ///
    /// Only agents the caller may actually invoke are returned (active, and `caller_may_invoke` on the agent's tier,
    /// so a customer never even sees an `internal` agent). A token's weight is the heaviest field it matches on the
    /// agent (key segment 5, display name 4, department 2, tool key 1, purpose/responsibilities 0.5) times its IDF
    /// across the catalog, so a rare, specific word ("vat") outweighs one every tax agent shares ("tax"). An agent
    /// that matches nothing is not returned: an empty list is an honest "no agent for this".
    pub fn rank(&self, input: &str, caller_tier: &str, limit: usize) -> Vec<RouteCandidate> {
        let query = route_tokens(input);
        if query.is_empty() || limit == 0 {
            return Vec::new();
        }
        let all = self.registry.all();
        // per-agent token -> best field weight
        let mut agent_tokens: Vec<(String, String, HashMap<String, f32>)> = Vec::new();
        let mut df: HashMap<String, usize> = HashMap::new();
        for def in &all {
            let mut fields: HashMap<String, f32> = HashMap::new();
            let mut add = |text: &str, weight: f32| {
                for t in route_tokens(text) {
                    let e = fields.entry(t).or_insert(0.0);
                    if weight > *e {
                        *e = weight;
                    }
                }
            };
            add(&def.key, 5.0);
            add(&def.display_name, 4.0);
            add(&def.department, 2.0);
            for t in &def.tools {
                add(&t.tool_key, 1.0);
            }
            add(&def.purpose, 0.5);
            for r in &def.responsibilities {
                add(r, 0.5);
            }
            for t in fields.keys() {
                *df.entry(t.clone()).or_insert(0) += 1;
            }
            agent_tokens.push((def.key.clone(), def.display_name.clone(), fields));
        }
        let n = all.len().max(1) as f32;
        let eligible: HashSet<String> = all.iter()
            .filter(|d| d.is_active && caller_may_invoke(d.permissions.tier_required.as_deref(), caller_tier))
            .map(|d| d.key.clone())
            .collect();

        let mut ranked: Vec<RouteCandidate> = Vec::new();
        for (key, name, fields) in agent_tokens {
            if !eligible.contains(&key) {
                continue;
            }
            let (mut score, mut matched) = (0.0f32, Vec::new());
            for q in &query {
                if let Some(w) = fields.get(q) {
                    let idf = (n / (1.0 + *df.get(q).unwrap_or(&0) as f32)).ln().max(0.1);
                    score += w * idf;
                    matched.push(q.clone());
                }
            }
            if score > 0.0 {
                ranked.push(RouteCandidate { key, display_name: name, score, matched });
            }
        }
        ranked.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal).then_with(|| a.key.cmp(&b.key)));
        ranked.truncate(limit);
        ranked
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

    fn agent(key: &str, name: &str, dept: &str, tier: &str) -> AgentDefinition {
        let mut d = AgentDefinition::new_minimal(key, name, AgentCategory::Customer, AgentTemplateKind::Specialist, LifecycleMode::MissionBased, dept, "Provide things within the domain.");
        d.permissions.tier_required = Some(tier.to_string());
        d
    }

    fn registry_of(defs: Vec<AgentDefinition>) -> AgentRegistry {
        let r = AgentRegistry::new();
        for d in defs {
            r.definitions.insert(d.key.clone(), d);
        }
        r
    }

    #[test]
    fn tokens_drop_stopwords_and_fold_plurals() {
        assert_eq!(route_tokens("How much VAT do I owe?"), vec!["vat", "owe"]);
        assert_eq!(route_tokens("my tax returns and Bills"), vec!["tax", "return", "bill"]);
        assert!(route_tokens("the a of").is_empty());
    }

    #[test]
    fn a_specific_word_outweighs_a_word_every_tax_agent_shares() {
        let reg = registry_of(vec![
            agent("tax.vat", "VAT Agent", "tax", "personal"),
            agent("tax.paye", "PAYE Agent", "tax", "personal"),
            agent("tax.excise", "Excise Agent", "tax", "personal"),
            agent("tax.calendar", "Tax Calendar Agent", "tax", "personal"),
        ]);
        let out = RegistryRouter::new(&reg).rank("how much VAT tax do I owe", "personal", 5);
        assert_eq!(out[0].key, "tax.vat");
        assert_eq!(out[0].matched, vec!["vat", "tax"]);
    }

    #[test]
    fn ranking_is_deterministic_with_ties_broken_by_key() {
        let reg = registry_of(vec![agent("z.same", "Same", "x", "personal"), agent("a.same", "Same", "x", "personal")]);
        let a = RegistryRouter::new(&reg).rank("same", "personal", 5);
        let b = RegistryRouter::new(&reg).rank("same", "personal", 5);
        assert_eq!(a, b);
        assert_eq!(a.iter().map(|c| c.key.as_str()).collect::<Vec<_>>(), vec!["a.same", "z.same"]);
    }

    #[test]
    fn a_caller_never_sees_agents_above_their_tier_and_a_higher_tier_reaches_lower_ones() {
        let reg = registry_of(vec![
            agent("tax.vat", "VAT Agent", "tax", "personal"),
            agent("team.cfo", "CFO VAT Oversight", "tax", "internal"),
            agent("bank.treasury", "Treasury VAT", "tax", "institutional"),
        ]);
        let router = RegistryRouter::new(&reg);
        let personal: Vec<_> = router.rank("vat", "personal", 10).into_iter().map(|c| c.key).collect();
        assert_eq!(personal, vec!["tax.vat"], "internal and institutional agents are invisible to a personal caller");
        let business: Vec<_> = router.rank("vat", "business", 10).into_iter().map(|c| c.key).collect();
        assert_eq!(business, vec!["tax.vat"], "business reaches personal-tier agents (hierarchy), not institutional");
        assert_eq!(router.rank("vat", "staff", 10).len(), 3, "staff reaches everything");
    }

    #[test]
    fn inactive_agents_and_unknown_tiers_are_not_routed_to() {
        let mut off = agent("tax.old", "Old VAT", "tax", "personal");
        off.is_active = false;
        let reg = registry_of(vec![off, agent("tax.vat", "VAT Agent", "tax", "personal")]);
        let router = RegistryRouter::new(&reg);
        assert_eq!(router.rank("vat", "personal", 10).len(), 1);
        assert!(router.rank("vat", "superuser", 10).is_empty(), "an unrecognised caller tier fails closed");
    }

    #[test]
    fn nothing_matching_is_an_honest_empty_list() {
        let reg = registry_of(vec![agent("tax.vat", "VAT Agent", "tax", "personal")]);
        assert!(RegistryRouter::new(&reg).rank("xylophone", "personal", 5).is_empty());
        assert!(RegistryRouter::new(&reg).rank("the a of", "personal", 5).is_empty());
    }

    #[test]
    fn the_limit_is_respected() {
        let reg = registry_of((0..6).map(|i| agent(&format!("tax.a{i}"), "Tax Agent", "tax", "personal")).collect());
        assert_eq!(RegistryRouter::new(&reg).rank("tax", "personal", 3).len(), 3);
    }

    /// The acceptance criterion from the build spec (W13), against the REAL 404-agent catalog on disk.
    fn real_registry() -> Option<AgentRegistry> {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let defs = crate::definition_loader::DefinitionLoader::load_all(&dir).ok()?;
        if defs.len() < 100 { return None; }
        Some(AgentRegistry::from_definitions(defs))
    }

    #[test]
    fn real_catalog_how_much_vat_do_i_owe_routes_to_tax_vat_first() {
        let Some(reg) = real_registry() else { return };
        let out = RegistryRouter::new(&reg).rank("how much VAT do I owe", "personal", 10);
        assert!(!out.is_empty());
        assert_eq!(out[0].key, "tax.vat", "got {:?}", out.iter().map(|c| &c.key).collect::<Vec<_>>());
    }

    #[test]
    fn real_catalog_other_common_questions_route_sensibly() {
        let Some(reg) = real_registry() else { return };
        let router = RegistryRouter::new(&reg);
        for (q, want) in [("calculate my PAYE on my salary", "tax.paye"), ("withholding tax on rent", "tax.withholding_tax")] {
            let out = router.rank(q, "personal", 5);
            assert_eq!(out.first().map(|c| c.key.as_str()), Some(want), "{q} -> {:?}", out.iter().map(|c| &c.key).collect::<Vec<_>>());
        }
    }

    #[test]
    fn real_catalog_a_customer_is_never_routed_to_an_internal_agent() {
        let Some(reg) = real_registry() else { return };
        let router = RegistryRouter::new(&reg);
        for q in ["cfo", "superadmin", "ciso security", "deployment release", "finance report"] {
            for tier in ["personal", "business", "institutional"] {
                for c in router.rank(q, tier, 50) {
                    let d = reg.get(&c.key).unwrap();
                    assert_ne!(d.permissions.tier_required.as_deref(), Some("internal"), "{tier} caller was offered internal agent {}", c.key);
                }
            }
        }
    }
}
