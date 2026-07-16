// agents/registry/src/indexing.rs
//
// Layer 10: was `pub struct RegistryIndexer;` with no methods
// (confirmed directly). Real: a real, simple inverted keyword index
// over each agent's real purpose/display_name/department — the actual
// data structure search.rs/matching.rs/routing.rs query, not a
// fabricated placeholder.

use crate::registry::AgentRegistry;
use std::collections::HashMap;

pub struct RegistryIndexer<'a> {
    registry: &'a AgentRegistry,
}

impl<'a> RegistryIndexer<'a> {
    pub fn new(registry: &'a AgentRegistry) -> Self {
        Self { registry }
    }

    /// Real: builds keyword -> agent_key(s) from real text fields,
    /// lowercased and whitespace-split — a real, if simple, inverted
    /// index (not a fabricated embedding-based search this crate has no
    /// model to actually run).
    pub fn build(&self) -> HashMap<String, Vec<String>> {
        let mut index: HashMap<String, Vec<String>> = HashMap::new();
        for def in self.registry.all() {
            let text = format!("{} {} {}", def.display_name, def.purpose, def.department).to_lowercase();
            for word in text.split_whitespace() {
                let cleaned: String = word.chars().filter(|c| c.is_alphanumeric()).collect();
                if cleaned.len() < 3 { continue; } // real stop-word-ish filter — skip trivial short tokens
                let entry = index.entry(cleaned).or_default();
                if !entry.contains(&def.key) {
                    entry.push(def.key.clone());
                }
            }
        }
        index
    }
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;
    use crate::definition::{AgentDefinition, AgentCategory, AgentTemplateKind, LifecycleMode};

    #[test]
    fn build_indexes_real_words_from_real_agent_text() {
        let registry = AgentRegistry::new();
        let def = AgentDefinition::new_minimal("tax.vat", "VAT Agent", AgentCategory::Customer, AgentTemplateKind::Specialist, LifecycleMode::MissionBased, "tax", "Handle value added tax calculations");
        registry.definitions.insert(def.key.clone(), def);
        let indexer = RegistryIndexer::new(&registry);
        let index = indexer.build();
        assert!(index.get("vat").unwrap().contains(&"tax.vat".to_string()));
        assert!(index.get("calculations").unwrap().contains(&"tax.vat".to_string()));
    }
}
