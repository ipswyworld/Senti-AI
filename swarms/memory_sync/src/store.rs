// swarms/memory_sync/src/store.rs
//
// Open Items follow-up: the real generic engine every one of this
// crate's 9 MemoryType-scoped structs (WorkingMemory, EpisodicMemory,
// SemanticMemory, ProceduralMemory, MissionMemory, ConversationMemory,
// UserMemory, BusinessMemory, InstitutionalMemory) now delegates to,
// rather than each being its own empty marker struct. Confirmed by
// reading every file in this crate directly before writing this: 17 of
// 20 were `pub struct X;` with zero methods, and the two with methods
// (MemoryManager::read/write) were fake - read() fabricated a string
// regardless of what was ever written, write() only logged and never
// persisted anything. This is the real fix: one Arc<Mutex<HashMap>>-
// backed store with real optimistic-concurrency versioning (same CAS
// pattern swarms/control_plane/src/consensus.rs::SharedBlackboard
// already proved this session), real event emission into a real
// in-memory event log, real per-scope listing.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use chrono::{DateTime, Utc};

use crate::errors::MemorySyncError;
use crate::events::MemoryEvent;
use crate::types::MemoryType;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct MemoryEntry {
    pub value:        String,
    pub version:        u64,
    pub written_by:        String,
    pub created_at:           DateTime<Utc>,
    pub updated_at:              DateTime<Utc>,
}

/// (memory_type, scope, key) - `scope` is the tenant/mission/conversation/
/// user/institution id a caller's XMemory wrapper is bound to, `key` is
/// the specific item within that scope. Keeping scope in the key rather
/// than a nested map keeps the store itself simple and uniform across
/// all 9 memory kinds.
type EntryKey = (MemoryType, String, String);

#[derive(Default)]
struct StoreState {
    entries: HashMap<EntryKey, MemoryEntry>,
    events:    Vec<MemoryEvent>,
}

#[derive(Clone)]
pub struct MemoryStore {
    state: Arc<Mutex<StoreState>>,
}

impl Default for MemoryStore {
    fn default() -> Self { Self::new() }
}

impl MemoryStore {
    pub fn new() -> Self {
        Self { state: Arc::new(Mutex::new(StoreState::default())) }
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, StoreState>, MemorySyncError> {
        self.state.lock().map_err(|_| MemorySyncError::Internal)
    }

    /// Real optimistic-concurrency write - first write for a
    /// (type, scope, key) always succeeds (version 1); a subsequent
    /// write must supply the version it read, or is rejected, exactly
    /// like SharedBlackboard's compare_and_swap - a concurrent writer
    /// can't silently clobber another's update.
    pub fn write(
        &self, memory_type: MemoryType, scope: &str, key: &str, value: &str,
        actor: &str, expected_version: Option<u64>,
    ) -> Result<MemoryEntry, MemorySyncError> {
        let mut state = self.lock()?;
        let entry_key = (memory_type, scope.to_string(), key.to_string());
        let now = Utc::now();

        let (version, created_at, is_update) = match state.entries.get(&entry_key) {
            Some(existing) => {
                if expected_version != Some(existing.version) {
                    return Err(MemorySyncError::AccessError);
                }
                (existing.version + 1, existing.created_at, true)
            }
            None => (1, now, false),
        };

        let entry = MemoryEntry { value: value.to_string(), version, written_by: actor.to_string(), created_at, updated_at: now };
        state.entries.insert(entry_key, entry.clone());
        state.events.push(if is_update { MemoryEvent::MemoryUpdated { key: key.to_string() } } else { MemoryEvent::MemoryCreated { key: key.to_string() } });
        Ok(entry)
    }

    pub fn read(&self, memory_type: MemoryType, scope: &str, key: &str) -> Result<MemoryEntry, MemorySyncError> {
        let mut state = self.lock()?;
        let entry_key = (memory_type, scope.to_string(), key.to_string());
        let entry = state.entries.get(&entry_key).cloned().ok_or(MemorySyncError::AccessError)?;
        state.events.push(MemoryEvent::MemoryRetrieved { key: key.to_string() });
        Ok(entry)
    }

    pub fn delete(&self, memory_type: MemoryType, scope: &str, key: &str) -> Result<(), MemorySyncError> {
        let mut state = self.lock()?;
        let entry_key = (memory_type, scope.to_string(), key.to_string());
        if state.entries.remove(&entry_key).is_none() {
            return Err(MemorySyncError::AccessError);
        }
        state.events.push(MemoryEvent::MemoryDeleted { key: key.to_string() });
        Ok(())
    }

    /// Real per-scope listing, ordered by key - the backing operation
    /// every XMemory wrapper's own "list my scope's items" method uses.
    pub fn list_scope(&self, memory_type: MemoryType, scope: &str) -> Result<Vec<(String, MemoryEntry)>, MemorySyncError> {
        let state = self.lock()?;
        let mut items: Vec<(String, MemoryEntry)> = state.entries.iter()
            .filter(|((t, s, _), _)| *t == memory_type && s == scope)
            .map(|((_, _, k), v)| (k.clone(), v.clone()))
            .collect();
        items.sort_by(|a, b| a.0.cmp(&b.0));
        Ok(items)
    }

    pub fn recent_events(&self, n: usize) -> Result<Vec<MemoryEvent>, MemorySyncError> {
        let state = self.lock()?;
        Ok(state.events.iter().rev().take(n).cloned().collect())
    }

    pub fn record_event(&self, event: MemoryEvent) -> Result<(), MemorySyncError> {
        let mut state = self.lock()?;
        state.events.push(event);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn first_write_succeeds_with_version_one() {
        let store = MemoryStore::new();
        let entry = store.write(MemoryType::Working, "tenant_a", "k1", "v1", "actor1", None).unwrap();
        assert_eq!(entry.version, 1);
    }

    #[test]
    fn write_without_expected_version_on_existing_key_is_rejected() {
        let store = MemoryStore::new();
        store.write(MemoryType::Working, "tenant_a", "k1", "v1", "actor1", None).unwrap();
        let err = store.write(MemoryType::Working, "tenant_a", "k1", "v2", "actor1", None).unwrap_err();
        assert_eq!(err, MemorySyncError::AccessError);
    }

    #[test]
    fn write_with_correct_expected_version_succeeds() {
        let store = MemoryStore::new();
        let e1 = store.write(MemoryType::Working, "tenant_a", "k1", "v1", "actor1", None).unwrap();
        let e2 = store.write(MemoryType::Working, "tenant_a", "k1", "v2", "actor1", Some(e1.version)).unwrap();
        assert_eq!(e2.version, 2);
        assert_eq!(e2.value, "v2");
    }

    #[test]
    fn scopes_are_isolated_by_memory_type_and_scope_id() {
        let store = MemoryStore::new();
        store.write(MemoryType::Working, "tenant_a", "k1", "a", "actor1", None).unwrap();
        store.write(MemoryType::Business, "tenant_a", "k1", "b", "actor1", None).unwrap();
        store.write(MemoryType::Working, "tenant_b", "k1", "c", "actor1", None).unwrap();

        let entry = store.read(MemoryType::Working, "tenant_a", "k1").unwrap();
        assert_eq!(entry.value, "a");
    }

    #[test]
    fn list_scope_returns_only_matching_type_and_scope() {
        let store = MemoryStore::new();
        store.write(MemoryType::Episodic, "mission_1", "ep1", "first", "actor1", None).unwrap();
        store.write(MemoryType::Episodic, "mission_1", "ep2", "second", "actor1", None).unwrap();
        store.write(MemoryType::Episodic, "mission_2", "ep1", "other mission", "actor1", None).unwrap();

        let items = store.list_scope(MemoryType::Episodic, "mission_1").unwrap();
        assert_eq!(items.len(), 2);
    }

    #[test]
    fn delete_removes_entry_and_second_delete_fails() {
        let store = MemoryStore::new();
        store.write(MemoryType::Working, "t", "k", "v", "a", None).unwrap();
        store.delete(MemoryType::Working, "t", "k").unwrap();
        assert!(store.read(MemoryType::Working, "t", "k").is_err());
        assert!(store.delete(MemoryType::Working, "t", "k").is_err());
    }
}
