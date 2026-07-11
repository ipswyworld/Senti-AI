// agents/security/src/metrics.rs
//
// Layer 10: was `pub struct SecurityMetrics;` with no methods
// (confirmed directly). Real: fleet-wide security posture derived from
// store.rs's real per-agent records — how many of the currently-known
// agents are quarantined, locked out, or carrying open incidents.

use crate::store::SecurityStore;
use dashmap::DashMap;

pub struct SecurityMetrics<'a> {
    store: &'a SecurityStore,
}

// SecurityStore doesn't expose iteration directly (agent_ids aren't
// tracked separately from their records) — metrics.rs is given the
// explicit id list by its caller (core/api, which already knows every
// live agent instance id from agents/lifecycle::LifecycleStore) rather
// than fabricating a registry this crate doesn't own.
impl<'a> SecurityMetrics<'a> {
    pub fn new(store: &'a SecurityStore) -> Self {
        Self { store }
    }

    pub fn quarantined_count(&self, agent_ids: &[String]) -> usize {
        agent_ids.iter().filter(|id| self.store.get(id).map(|r| r.quarantined).unwrap_or(false)).count()
    }

    pub fn locked_count(&self, agent_ids: &[String]) -> usize {
        agent_ids.iter().filter(|id| self.store.is_locked(id)).count()
    }

    pub fn agents_with_open_incidents(&self, agent_ids: &[String]) -> DashMap<String, usize> {
        let result = DashMap::new();
        for id in agent_ids {
            if let Some(record) = self.store.get(id) {
                let open = record.incidents.iter().filter(|i| !i.closed).count();
                if open > 0 {
                    result.insert(id.clone(), open);
                }
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn quarantined_count_reflects_real_store_state() {
        let store = SecurityStore::new();
        store.quarantine("a1");
        let metrics = SecurityMetrics::new(&store);
        let ids = vec!["a1".to_string(), "a2".to_string()];
        assert_eq!(metrics.quarantined_count(&ids), 1);
    }
}
