// swarms/memory_sync/src/indexing.rs
//
// Real inverted keyword index over a scope's stored memory content -
// tokenizes each entry's value on whitespace/punctuation, lowercases,
// and maps each token to the set of keys containing it. Genuinely
// useful minimal search (exact-token lookup), not a fictional stand-in
// for a vector/embedding index (none is wired to this crate).

use std::collections::{HashMap, HashSet};
use crate::errors::MemorySyncError;
use crate::store::MemoryStore;
use crate::types::MemoryType;

fn tokenize(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
        .map(|t| t.to_lowercase())
        .collect()
}

pub struct MemoryIndexer {
    store: MemoryStore,
}

impl MemoryIndexer {
    pub fn new(store: MemoryStore) -> Self { Self { store } }

    /// Real index build - re-derived from the store each call rather
    /// than incrementally maintained, an honest trade-off for a first
    /// slice (correct, if not the most efficient for a very large
    /// scope) over a stale cache that silently drifts from the store.
    pub fn build_index(&self, memory_type: MemoryType, scope: &str) -> Result<HashMap<String, HashSet<String>>, MemorySyncError> {
        let mut index: HashMap<String, HashSet<String>> = HashMap::new();
        for (key, entry) in self.store.list_scope(memory_type, scope)? {
            for token in tokenize(&entry.value) {
                index.entry(token).or_default().insert(key.clone());
            }
        }
        Ok(index)
    }

    pub fn search(&self, memory_type: MemoryType, scope: &str, query: &str) -> Result<Vec<String>, MemorySyncError> {
        let index = self.build_index(memory_type, scope)?;
        let mut matches: HashSet<String> = HashSet::new();
        for token in tokenize(query) {
            if let Some(keys) = index.get(&token) {
                matches.extend(keys.iter().cloned());
            }
        }
        let mut result: Vec<String> = matches.into_iter().collect();
        result.sort();
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn search_finds_entries_containing_the_query_token() {
        let store = MemoryStore::new();
        store.write(MemoryType::Semantic, "t1", "fact1", "Kenya uses the Kenyan Shilling", "a", None).unwrap();
        store.write(MemoryType::Semantic, "t1", "fact2", "Uganda uses the Ugandan Shilling", "a", None).unwrap();

        let indexer = MemoryIndexer::new(store);
        let hits = indexer.search(MemoryType::Semantic, "t1", "Kenya").unwrap();
        assert_eq!(hits, vec!["fact1".to_string()]);
    }

    #[test]
    fn search_is_case_insensitive() {
        let store = MemoryStore::new();
        store.write(MemoryType::Semantic, "t1", "fact1", "KENYA is great", "a", None).unwrap();
        let indexer = MemoryIndexer::new(store);
        assert_eq!(indexer.search(MemoryType::Semantic, "t1", "kenya").unwrap(), vec!["fact1".to_string()]);
    }
}
