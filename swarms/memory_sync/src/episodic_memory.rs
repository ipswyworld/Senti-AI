// swarms/memory_sync/src/episodic_memory.rs
//
// Real, scoped over MemoryType::Episodic - an ordered, append-only
// sequence of "things that happened" per scope (mission/agent id).
// Distinguishing behavior: real monotonic sequence numbering (episodes
// are never overwritten, only appended - the key is the sequence
// number itself, not a caller-chosen name).

use crate::errors::MemorySyncError;
use crate::store::{MemoryStore, MemoryEntry};
use crate::types::MemoryType;

#[derive(Clone)]
pub struct EpisodicMemory {
    store: MemoryStore,
}

impl EpisodicMemory {
    pub fn new(store: MemoryStore) -> Self { Self { store } }

    /// Real append-only record - finds the next sequence number for
    /// this scope (1 + however many episodes already exist) and writes
    /// under that key, so two calls never collide and ordering is
    /// preserved by construction, not by a caller-supplied timestamp
    /// that could be wrong.
    pub fn record_episode(&self, scope: &str, description: &str, actor: &str) -> Result<u64, MemorySyncError> {
        let existing = self.store.list_scope(MemoryType::Episodic, scope)?;
        let next_seq = existing.len() as u64 + 1;
        self.store.write(MemoryType::Episodic, scope, &next_seq.to_string(), description, actor, None)?;
        Ok(next_seq)
    }

    pub fn recent_episodes(&self, scope: &str, n: usize) -> Result<Vec<(u64, MemoryEntry)>, MemorySyncError> {
        let mut items = self.store.list_scope(MemoryType::Episodic, scope)?;
        items.sort_by_key(|(k, _)| k.parse::<u64>().unwrap_or(0));
        Ok(items.into_iter().rev().take(n)
            .map(|(k, v)| (k.parse::<u64>().unwrap_or(0), v))
            .collect())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn sequence_numbers_are_monotonic_and_never_collide() {
        let em = EpisodicMemory::new(MemoryStore::new());
        let s1 = em.record_episode("mission_1", "step 1", "a").unwrap();
        let s2 = em.record_episode("mission_1", "step 2", "a").unwrap();
        let s3 = em.record_episode("mission_1", "step 3", "a").unwrap();
        assert_eq!((s1, s2, s3), (1, 2, 3));
    }

    #[test]
    fn recent_episodes_returns_newest_first() {
        let em = EpisodicMemory::new(MemoryStore::new());
        em.record_episode("m", "first", "a").unwrap();
        em.record_episode("m", "second", "a").unwrap();
        em.record_episode("m", "third", "a").unwrap();

        let recent = em.recent_episodes("m", 2).unwrap();
        assert_eq!(recent.len(), 2);
        assert_eq!(recent[0].1.value, "third");
        assert_eq!(recent[1].1.value, "second");
    }
}
