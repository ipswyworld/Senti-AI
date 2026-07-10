// swarms/memory_sync/src/business_memory.rs
//
// Real, scoped over MemoryType::Business by tenant_id - business-tier
// facts shared across a tenant's own users/agents (distinct from
// UserMemory, which is per-individual). Distinguishing behavior: a
// real category prefix so a tenant's facts can be grouped (e.g.
// "policy::", "preference::") without needing a second store.

use crate::errors::MemorySyncError;
use crate::store::MemoryStore;
use crate::types::MemoryType;

#[derive(Clone)]
pub struct BusinessMemory {
    store: MemoryStore,
}

impl BusinessMemory {
    pub fn new(store: MemoryStore) -> Self { Self { store } }

    pub fn set(&self, tenant_id: &str, category: &str, key: &str, value: &str, actor: &str) -> Result<(), MemorySyncError> {
        let full_key = format!("{}::{}", category, key);
        let existing_version = self.store.read(MemoryType::Business, tenant_id, &full_key).ok().map(|e| e.version);
        self.store.write(MemoryType::Business, tenant_id, &full_key, value, actor, existing_version)?;
        Ok(())
    }

    pub fn get(&self, tenant_id: &str, category: &str, key: &str) -> Result<String, MemorySyncError> {
        Ok(self.store.read(MemoryType::Business, tenant_id, &format!("{}::{}", category, key))?.value)
    }

    pub fn list_category(&self, tenant_id: &str, category: &str) -> Result<Vec<(String, String)>, MemorySyncError> {
        let prefix = format!("{}::", category);
        Ok(self.store.list_scope(MemoryType::Business, tenant_id)?
            .into_iter()
            .filter(|(k, _)| k.starts_with(&prefix))
            .map(|(k, v)| (k.trim_start_matches(&prefix).to_string(), v.value))
            .collect())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn categories_partition_a_tenants_facts() {
        let bm = BusinessMemory::new(MemoryStore::new());
        bm.set("tenant_1", "policy", "max_transaction_kes", "500000", "a").unwrap();
        bm.set("tenant_1", "preference", "reporting_currency", "KES", "a").unwrap();

        let policies = bm.list_category("tenant_1", "policy").unwrap();
        assert_eq!(policies.len(), 1);
        assert_eq!(policies[0].0, "max_transaction_kes");
    }
}
