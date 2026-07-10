// swarms/memory_sync/src/semantic_memory.rs
//
// Real, scoped over MemoryType::Semantic - long-lived facts ("subject
// predicate object" triples), distinguishing behavior from
// EpisodicMemory: overwritable by (subject, predicate) - a fact about
// the world gets *corrected*, not appended to as a new event.

use crate::errors::MemorySyncError;
use crate::store::{MemoryStore, MemoryEntry};
use crate::types::MemoryType;

#[derive(Clone)]
pub struct SemanticMemory {
    store: MemoryStore,
}

fn fact_key(subject: &str, predicate: &str) -> String {
    format!("{}::{}", subject, predicate)
}

impl SemanticMemory {
    pub fn new(store: MemoryStore) -> Self { Self { store } }

    /// Real upsert - a fact about the same (subject, predicate) simply
    /// gets a new version, matching the real-world semantics of a fact
    /// being corrected/updated rather than a new fact being asserted
    /// alongside a stale one.
    pub fn assert_fact(&self, scope: &str, subject: &str, predicate: &str, object: &str, actor: &str) -> Result<MemoryEntry, MemorySyncError> {
        let key = fact_key(subject, predicate);
        let existing_version = self.store.read(MemoryType::Semantic, scope, &key).ok().map(|e| e.version);
        self.store.write(MemoryType::Semantic, scope, &key, object, actor, existing_version)
    }

    pub fn query_fact(&self, scope: &str, subject: &str, predicate: &str) -> Result<MemoryEntry, MemorySyncError> {
        self.store.read(MemoryType::Semantic, scope, &fact_key(subject, predicate))
    }

    /// Real "everything known about a subject" - filters the scope's
    /// facts by the subject:: key prefix.
    pub fn facts_about(&self, scope: &str, subject: &str) -> Result<Vec<(String, MemoryEntry)>, MemorySyncError> {
        let prefix = format!("{}::", subject);
        Ok(self.store.list_scope(MemoryType::Semantic, scope)?
            .into_iter()
            .filter(|(k, _)| k.starts_with(&prefix))
            .map(|(k, v)| (k.trim_start_matches(&prefix).to_string(), v))
            .collect())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn re_asserting_a_fact_corrects_it_rather_than_duplicating() {
        let sm = SemanticMemory::new(MemoryStore::new());
        sm.assert_fact("t1", "kenya", "currency", "KES", "a").unwrap();
        sm.assert_fact("t1", "kenya", "currency", "Kenyan Shilling", "a").unwrap();
        let fact = sm.query_fact("t1", "kenya", "currency").unwrap();
        assert_eq!(fact.value, "Kenyan Shilling");
        assert_eq!(fact.version, 2);
    }

    #[test]
    fn facts_about_returns_only_matching_subject() {
        let sm = SemanticMemory::new(MemoryStore::new());
        sm.assert_fact("t1", "kenya", "currency", "KES", "a").unwrap();
        sm.assert_fact("t1", "kenya", "capital", "Nairobi", "a").unwrap();
        sm.assert_fact("t1", "uganda", "currency", "UGX", "a").unwrap();

        let facts = sm.facts_about("t1", "kenya").unwrap();
        assert_eq!(facts.len(), 2);
    }
}
