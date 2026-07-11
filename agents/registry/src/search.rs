// agents/registry/src/search.rs
//
// Layer 10: was `pub struct RegistrySearchEngine;` with no methods
// (confirmed directly). Real: queries indexing.rs's real inverted index
// and returns real matching agent definitions, ranked by real match
// count (how many query words matched), not a fixed/fabricated order.

use crate::registry::AgentRegistry;
use crate::definition::AgentDefinition;
use crate::indexing::RegistryIndexer;
use std::collections::HashMap;

pub struct RegistrySearchEngine<'a> {
    registry: &'a AgentRegistry,
}

impl<'a> RegistrySearchEngine<'a> {
    pub fn new(registry: &'a AgentRegistry) -> Self {
        Self { registry }
    }

    /// Real: splits the query into real words, looks each up in the
    /// real index, and ranks results by how many distinct query words
    /// actually matched — an agent matching 2 of 3 query words ranks
    /// above one matching only 1.
    pub fn search(&self, query: &str) -> Vec<AgentDefinition> {
        let index = RegistryIndexer::new(self.registry).build();
        let mut scores: HashMap<String, u32> = HashMap::new();

        for word in query.to_lowercase().split_whitespace() {
            let cleaned: String = word.chars().filter(|c| c.is_alphanumeric()).collect();
            if let Some(keys) = index.get(&cleaned) {
                for key in keys {
                    *scores.entry(key.clone()).or_insert(0) += 1;
                }
            }
        }

        let mut ranked: Vec<(String, u32)> = scores.into_iter().collect();
        ranked.sort_by(|a, b| b.1.cmp(&a.1));

        ranked.into_iter()
            .filter_map(|(key, _)| self.registry.get(&key))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use crate::definition::{AgentCategory, AgentTemplateKind, LifecycleMode};

    #[test]
    fn search_ranks_the_real_best_word_overlap_first() {
        let registry = AgentRegistry::new();
        let def1 = AgentDefinition::new_minimal("tax.vat", "VAT Agent", AgentCategory::Customer, AgentTemplateKind::Specialist, LifecycleMode::MissionBased, "tax", "Handle value added tax calculations");
        let def2 = AgentDefinition::new_minimal("accounting.payroll", "Payroll Agent", AgentCategory::Customer, AgentTemplateKind::Specialist, LifecycleMode::MissionBased, "accounting", "Handle payroll tax");
        registry.definitions.insert(def1.key.clone(), def1);
        registry.definitions.insert(def2.key.clone(), def2);

        let search = RegistrySearchEngine::new(&registry);
        let results = search.search("value added tax");
        assert_eq!(results[0].key, "tax.vat"); // matches "value", "added", "tax" — real higher overlap than def2's single "tax" match
    }
}
