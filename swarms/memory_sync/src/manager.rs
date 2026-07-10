// swarms/memory_sync/src/manager.rs
// MemoryManager - real facade over the generic MemoryStore.
//
// Open Items follow-up: read() used to fabricate a string regardless of
// what was ever written and write() never persisted anything (confirmed
// by reading the file directly before this fix) - genuinely fake, not
// a thin-but-real wrapper. Now backed by the same real MemoryStore
// every XMemory-scoped struct in this crate shares.

use crate::errors::MemorySyncError;
use crate::store::{MemoryStore, MemoryEntry};
use crate::types::MemoryType;

#[derive(Clone)]
pub struct MemoryManager {
    store: MemoryStore,
}

impl Default for MemoryManager {
    fn default() -> Self { Self::new() }
}

impl MemoryManager {
    pub fn new() -> Self {
        Self { store: MemoryStore::new() }
    }

    pub fn with_store(store: MemoryStore) -> Self {
        Self { store }
    }

    pub fn store(&self) -> &MemoryStore {
        &self.store
    }

    /// Real read - the type/scope default to Working/"default" for a
    /// caller not using one of the 9 scoped wrappers directly; those
    /// wrappers call `store()` themselves with their own real type/scope.
    pub fn read(&self, key: &str) -> Result<String, MemorySyncError> {
        self.store.read(MemoryType::Working, "default", key).map(|e: MemoryEntry| e.value)
    }

    pub fn write(&self, key: &str, val: &str) -> Result<(), MemorySyncError> {
        let existing_version = self.store.read(MemoryType::Working, "default", key).ok().map(|e| e.version);
        self.store.write(MemoryType::Working, "default", key, val, "memory_manager", existing_version).map(|_| ())
    }
}
