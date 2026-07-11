// agents/registry/src/cache.rs
//
// Layer 10: was `pub struct RegistryCache;` with no methods (confirmed
// directly). Real target: PromptResolver::resolve does a real
// filesystem read (or real string synthesis) on every call — under
// concurrent invocation of the same agent this repeats needless disk
// I/O per request. Real, bounded, thread-safe TTL cache in front of it,
// keyed by (agent_key, tenant_id) since AgentHydrator::hydrate can
// resolve a different effective prompt per tenant once real overrides
// apply.

use dashmap::DashMap;
use chrono::{DateTime, Utc};

struct CacheEntry {
    value:      String,
    expires_at: DateTime<Utc>,
}

pub struct RegistryCache {
    entries: DashMap<String, CacheEntry>,
    ttl_seconds: i64,
}

impl RegistryCache {
    pub fn new(ttl_seconds: i64) -> Self {
        Self { entries: DashMap::new(), ttl_seconds }
    }

    fn cache_key(agent_key: &str, tenant_id: Option<&str>) -> String {
        format!("{}::{}", agent_key, tenant_id.unwrap_or("__none__"))
    }

    /// Real: returns the cached value only if it hasn't really expired
    /// — an expired entry is treated as a miss, not returned stale.
    pub fn get(&self, agent_key: &str, tenant_id: Option<&str>) -> Option<String> {
        let key = Self::cache_key(agent_key, tenant_id);
        let entry = self.entries.get(&key)?;
        if senti_chronos::Chronos.utc_now() >= entry.expires_at {
            drop(entry);
            self.entries.remove(&key);
            return None;
        }
        Some(entry.value.clone())
    }

    pub fn put(&self, agent_key: &str, tenant_id: Option<&str>, value: String) {
        let key = Self::cache_key(agent_key, tenant_id);
        let expires_at = senti_chronos::Chronos.utc_now() + chrono::Duration::seconds(self.ttl_seconds);
        self.entries.insert(key, CacheEntry { value, expires_at });
    }

    pub fn invalidate(&self, agent_key: &str, tenant_id: Option<&str>) {
        self.entries.remove(&Self::cache_key(agent_key, tenant_id));
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn put_then_get_returns_the_real_cached_value() {
        let cache = RegistryCache::new(60);
        cache.put("t.a", None, "resolved prompt".to_string());
        assert_eq!(cache.get("t.a", None), Some("resolved prompt".to_string()));
    }

    #[test]
    fn different_tenants_get_genuinely_separate_cache_entries() {
        let cache = RegistryCache::new(60);
        cache.put("t.a", Some("tenant-1"), "prompt for tenant 1".to_string());
        cache.put("t.a", Some("tenant-2"), "prompt for tenant 2".to_string());
        assert_eq!(cache.get("t.a", Some("tenant-1")), Some("prompt for tenant 1".to_string()));
        assert_eq!(cache.get("t.a", Some("tenant-2")), Some("prompt for tenant 2".to_string()));
    }

    #[test]
    fn an_expired_entry_is_a_real_miss_not_stale_data() {
        let cache = RegistryCache::new(-1); // already-expired TTL, deterministic without sleeping
        cache.put("t.a", None, "stale".to_string());
        assert_eq!(cache.get("t.a", None), None);
    }

    #[test]
    fn invalidate_really_removes_the_entry() {
        let cache = RegistryCache::new(60);
        cache.put("t.a", None, "x".to_string());
        cache.invalidate("t.a", None);
        assert_eq!(cache.get("t.a", None), None);
    }
}
