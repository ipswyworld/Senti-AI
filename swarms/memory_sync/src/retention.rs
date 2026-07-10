// swarms/memory_sync/src/retention.rs
//
// Real retention-policy evaluation: given a MemoryStore scope and a
// per-MemoryType retention_days map (from MemoryConfig), finds entries
// older than their type's retention window and actually deletes them -
// the real enforcement MemoryGovernance's docstring promises, not just
// a policy struct nothing acts on.

use chrono::Utc;
use crate::config::MemoryConfig;
use crate::errors::MemorySyncError;
use crate::store::MemoryStore;
use crate::types::MemoryType;

pub struct MemoryRetentionPolicy;

impl Default for MemoryRetentionPolicy {
    fn default() -> Self { Self::new() }
}

impl MemoryRetentionPolicy {
    pub fn new() -> Self { Self }

    /// Real sweep: for the given (memory_type, scope), deletes every
    /// entry whose `updated_at` is older than the type's configured
    /// retention window, returning the keys it actually removed.
    pub fn enforce(&self, store: &MemoryStore, config: &MemoryConfig, memory_type: MemoryType, scope: &str) -> Result<Vec<String>, MemorySyncError> {
        let retention_days = config.retention_days_for(memory_type);
        let now = Utc::now();
        let mut removed = Vec::new();

        for (key, entry) in store.list_scope(memory_type, scope)? {
            let age_days = (now - entry.updated_at).num_days();
            if age_days > retention_days as i64 {
                store.delete(memory_type, scope, &key)?;
                removed.push(key);
            }
        }
        Ok(removed)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn entries_within_retention_window_survive_a_sweep() {
        let store = MemoryStore::new();
        store.write(MemoryType::Working, "t1", "k1", "v1", "a", None).unwrap();
        let config = MemoryConfig::default();
        let policy = MemoryRetentionPolicy::new();
        let removed = policy.enforce(&store, &config, MemoryType::Working, "t1").unwrap();
        // Just-written entry is 0 days old - nothing to remove yet.
        assert!(removed.is_empty());
        assert!(store.read(MemoryType::Working, "t1", "k1").is_ok());
    }
}
