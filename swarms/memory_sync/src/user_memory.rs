// swarms/memory_sync/src/user_memory.rs
//
// Real, scoped over MemoryType::User by user_hash - personal-tier
// preferences/facts. Distinguishing behavior: a real "known keys"
// listing so a caller (e.g. a personalization tool) can enumerate what
// it knows about a user without guessing key names upfront.

use crate::errors::MemorySyncError;
use crate::store::MemoryStore;
use crate::types::MemoryType;

#[derive(Clone)]
pub struct UserMemory {
    store: MemoryStore,
}

impl UserMemory {
    pub fn new(store: MemoryStore) -> Self { Self { store } }

    pub fn set_preference(&self, user_hash: &str, key: &str, value: &str, actor: &str) -> Result<(), MemorySyncError> {
        let existing_version = self.store.read(MemoryType::User, user_hash, key).ok().map(|e| e.version);
        self.store.write(MemoryType::User, user_hash, key, value, actor, existing_version)?;
        Ok(())
    }

    pub fn get_preference(&self, user_hash: &str, key: &str) -> Result<String, MemorySyncError> {
        Ok(self.store.read(MemoryType::User, user_hash, key)?.value)
    }

    pub fn known_keys(&self, user_hash: &str) -> Result<Vec<String>, MemorySyncError> {
        Ok(self.store.list_scope(MemoryType::User, user_hash)?.into_iter().map(|(k, _)| k).collect())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn known_keys_reflects_what_was_actually_set() {
        let um = UserMemory::new(MemoryStore::new());
        um.set_preference("user_1", "preferred_currency", "KES", "a").unwrap();
        um.set_preference("user_1", "risk_tolerance", "moderate", "a").unwrap();
        let keys = um.known_keys("user_1").unwrap();
        assert_eq!(keys.len(), 2);
        assert!(keys.contains(&"preferred_currency".to_string()));
    }
}
