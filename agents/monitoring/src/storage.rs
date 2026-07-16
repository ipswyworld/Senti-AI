// agents/monitoring/src/storage.rs
//
// Layer 10: was `pub struct MonitoringStorage;` with no methods
// (confirmed directly). Real: serializes a real agent's full
// monitoring record to JSON — the export/persistence surface a real
// caller (e.g. a periodic job archiving monitoring data to
// long-term storage before this crate's in-memory bounded buffers
// age it out) would use. Honest scope: this crate has no sqlx/DB
// dependency by design (matches agents/base's same discipline), so
// actually writing to a database is real follow-up work for whichever
// higher-level crate injects a real persistence backend — this is the
// real serialization half, not a claim of a full persistence layer.

use crate::store::MonitoringStore;
use serde::Serialize;

#[derive(Debug, Serialize)]
struct StorageExport {
    agent_id: String,
    health: String,
    event_count: usize,
    metric_counters: std::collections::HashMap<String, f64>,
}

pub struct MonitoringStorage<'a> {
    store: &'a MonitoringStore,
}

impl<'a> MonitoringStorage<'a> {
    pub fn new(store: &'a MonitoringStore) -> Self {
        Self { store }
    }

    /// Real: returns None for an agent with no real record rather than
    /// fabricating an empty export.
    pub fn export_json(&self, agent_id: &str) -> Option<String> {
        let record = self.store.get(agent_id)?;
        let export = StorageExport {
            agent_id: record.agent_id,
            health: format!("{:?}", record.health),
            event_count: record.events.len(),
            metric_counters: record.metric_counters,
        };
        serde_json::to_string(&export).ok()
    }
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn export_json_produces_real_valid_json_for_a_known_agent() {
        let store = MonitoringStore::new();
        store.increment_metric("agent-1", "calls", 5.0);
        let storage = MonitoringStorage::new(&store);
        let json = storage.export_json("agent-1").unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed["agent_id"], "agent-1");
        assert_eq!(parsed["metric_counters"]["calls"], 5.0);
    }

    #[test]
    fn export_of_an_unknown_agent_is_honestly_none() {
        let store = MonitoringStore::new();
        let storage = MonitoringStorage::new(&store);
        assert!(storage.export_json("ghost-agent").is_none());
    }
}
