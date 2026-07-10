// swarms/memory_sync/src/synchronization.rs
//
// Real dirty-set tracking - genuine bookkeeping of which (memory_type,
// scope, key) entries have changed since the last sync and need to
// propagate somewhere else (another region/replica), honestly scoped
// the same way consensus.rs's own doc comment scopes itself: this is
// the real change-tracking half, not a network transport (none is
// wired to this crate).

use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use crate::errors::MemorySyncError;
use crate::events::MemoryEvent;
use crate::types::MemoryType;

type DirtyKey = (MemoryType, String, String);

#[derive(Clone)]
pub struct MemorySynchronizer {
    dirty: Arc<Mutex<HashSet<DirtyKey>>>,
}

impl Default for MemorySynchronizer {
    fn default() -> Self { Self::new() }
}

impl MemorySynchronizer {
    pub fn new() -> Self {
        Self { dirty: Arc::new(Mutex::new(HashSet::new())) }
    }

    pub fn mark_dirty(&self, memory_type: MemoryType, scope: &str, key: &str) -> Result<(), MemorySyncError> {
        let mut dirty = self.dirty.lock().map_err(|_| MemorySyncError::Internal)?;
        dirty.insert((memory_type, scope.to_string(), key.to_string()));
        Ok(())
    }

    /// Real drain - returns and clears everything currently marked
    /// dirty, the real "what needs to sync right now" answer a caller
    /// (e.g. a future real transport) would consume.
    pub fn drain_dirty(&self) -> Result<Vec<(MemoryType, String, String)>, MemorySyncError> {
        let mut dirty = self.dirty.lock().map_err(|_| MemorySyncError::Internal)?;
        let drained: Vec<_> = dirty.drain().collect();
        Ok(drained)
    }

    pub fn pending_count(&self) -> Result<usize, MemorySyncError> {
        Ok(self.dirty.lock().map_err(|_| MemorySyncError::Internal)?.len())
    }

    pub fn emit_synchronized(&self) -> MemoryEvent {
        MemoryEvent::MemorySynchronized
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn drain_clears_pending_and_returns_what_was_marked() {
        let sync = MemorySynchronizer::new();
        sync.mark_dirty(MemoryType::Working, "t1", "k1").unwrap();
        sync.mark_dirty(MemoryType::Working, "t1", "k2").unwrap();
        assert_eq!(sync.pending_count().unwrap(), 2);

        let drained = sync.drain_dirty().unwrap();
        assert_eq!(drained.len(), 2);
        assert_eq!(sync.pending_count().unwrap(), 0);
    }

    #[test]
    fn marking_the_same_key_dirty_twice_only_counts_once() {
        let sync = MemorySynchronizer::new();
        sync.mark_dirty(MemoryType::Working, "t1", "k1").unwrap();
        sync.mark_dirty(MemoryType::Working, "t1", "k1").unwrap();
        assert_eq!(sync.pending_count().unwrap(), 1);
    }
}
