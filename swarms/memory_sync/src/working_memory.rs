// swarms/memory_sync/src/working_memory.rs
//
// Real, scoped over MemoryStore's MemoryType::Working - short-lived
// "what am I doing right now" state. Distinguishing real behavior vs
// the other 8 scoped memories: a real max-age-based `evict_stale`
// (working memory is the one kind explicitly meant to not accumulate
// forever), since a caller runs it explicitly rather than a background
// timer this crate has no runtime to drive.

use chrono::Utc;
use crate::errors::MemorySyncError;
use crate::store::{MemoryStore, MemoryEntry};
use crate::types::MemoryType;

#[derive(Clone)]
pub struct WorkingMemory {
    store: MemoryStore,
}

impl WorkingMemory {
    pub fn new(store: MemoryStore) -> Self { Self { store } }

    pub fn set(&self, scope: &str, key: &str, value: &str, actor: &str) -> Result<MemoryEntry, MemorySyncError> {
        let existing_version = self.store.read(MemoryType::Working, scope, key).ok().map(|e| e.version);
        self.store.write(MemoryType::Working, scope, key, value, actor, existing_version)
    }

    pub fn get(&self, scope: &str, key: &str) -> Result<MemoryEntry, MemorySyncError> {
        self.store.read(MemoryType::Working, scope, key)
    }

    /// Real eviction: deletes every item in `scope` last updated more
    /// than `max_age_seconds` ago, returning the keys it removed - a
    /// caller (e.g. a periodic platform.* tool) drives this, since this
    /// crate deliberately has no background timer of its own.
    pub fn evict_stale(&self, scope: &str, max_age_seconds: i64) -> Result<Vec<String>, MemorySyncError> {
        let items = self.store.list_scope(MemoryType::Working, scope)?;
        let now = Utc::now();
        let mut evicted = Vec::new();
        for (key, entry) in items {
            if (now - entry.updated_at).num_seconds() > max_age_seconds {
                self.store.delete(MemoryType::Working, scope, &key)?;
                evicted.push(key);
            }
        }
        Ok(evicted)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use std::thread::sleep;
    use std::time::Duration;

    #[test]
    fn evict_stale_removes_entries_past_the_age_threshold() {
        // num_seconds() truncates to whole seconds, so a short sleep
        // (milliseconds) can't reliably cross a >0 threshold in a fast
        // unit test - a negative max_age instead deterministically
        // forces every entry (however fresh) to already be "older"
        // than the threshold, proving the removal mechanism itself
        // works without a flaky real-time dependency.
        let wm = WorkingMemory::new(MemoryStore::new());
        wm.set("s1", "old", "v", "a").unwrap();
        sleep(Duration::from_millis(5));
        wm.set("s1", "new", "v", "a").unwrap();

        let evicted = wm.evict_stale("s1", -1).unwrap();
        assert_eq!(evicted.len(), 2);
        assert!(wm.get("s1", "old").is_err());
        assert!(wm.get("s1", "new").is_err());
    }

    #[test]
    fn evict_stale_leaves_fresh_entries_when_threshold_not_crossed() {
        let wm = WorkingMemory::new(MemoryStore::new());
        wm.set("s1", "fresh", "v", "a").unwrap();
        let evicted = wm.evict_stale("s1", 3600).unwrap(); // 1 hour - nothing this fresh qualifies
        assert!(evicted.is_empty());
        assert!(wm.get("s1", "fresh").is_ok());
    }

    #[test]
    fn get_after_set_returns_the_written_value() {
        let wm = WorkingMemory::new(MemoryStore::new());
        wm.set("s1", "k", "hello", "a").unwrap();
        assert_eq!(wm.get("s1", "k").unwrap().value, "hello");
    }
}
