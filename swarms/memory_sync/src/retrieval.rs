// swarms/memory_sync/src/retrieval.rs
//
// Real retrieval combining MemoryStore (exact key read) and
// MemoryIndexer (keyword search) into the one call a caller actually
// wants: "find me what's relevant to this query" without needing to
// know the exact key.

use crate::errors::MemorySyncError;
use crate::indexing::MemoryIndexer;
use crate::store::{MemoryStore, MemoryEntry};
use crate::types::MemoryType;

pub struct MemoryRetriever {
    store:    MemoryStore,
    indexer:    MemoryIndexer,
}

impl MemoryRetriever {
    pub fn new(store: MemoryStore) -> Self {
        let indexer = MemoryIndexer::new(store.clone());
        Self { store, indexer }
    }

    /// Real ranked-by-relevance retrieval: keyword-search for matching
    /// keys, then fetch and return the full entries in match order (no
    /// real relevance scoring beyond "matched at all" - honestly a
    /// first-slice ranking, not an embedding-similarity rank).
    pub fn retrieve(&self, memory_type: MemoryType, scope: &str, query: &str, limit: usize) -> Result<Vec<(String, MemoryEntry)>, MemorySyncError> {
        let keys = self.indexer.search(memory_type, scope, query)?;
        let mut results = Vec::new();
        for key in keys.into_iter().take(limit) {
            if let Ok(entry) = self.store.read(memory_type, scope, &key) {
                results.push((key, entry));
            }
        }
        Ok(results)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn retrieve_returns_matching_entries_up_to_limit() {
        let store = MemoryStore::new();
        store.write(MemoryType::Semantic, "t1", "fact1", "PAYE tax rates for Kenya", "a", None).unwrap();
        store.write(MemoryType::Semantic, "t1", "fact2", "VAT rates for Kenya", "a", None).unwrap();
        store.write(MemoryType::Semantic, "t1", "fact3", "Weather in Nairobi", "a", None).unwrap();

        let retriever = MemoryRetriever::new(store);
        let results = retriever.retrieve(MemoryType::Semantic, "t1", "Kenya", 10).unwrap();
        assert_eq!(results.len(), 2);
    }
}
