// agents/lifecycle/src/checkpoints.rs
//
// Layer 10: was `pub struct AgentCheckpoint;` with no methods
// (confirmed directly). Real: thin, purpose-named wrapper over
// LifecycleStore's real checkpoint storage (monotonic sequence numbers,
// real timestamps) — the crate-external surface other modules/crates
// use rather than reaching into store.rs directly.

use crate::store::LifecycleStore;

pub struct AgentCheckpoint<'a> {
    store: &'a LifecycleStore,
}

impl<'a> AgentCheckpoint<'a> {
    pub fn new(store: &'a LifecycleStore) -> Self {
        Self { store }
    }

    /// Real: persists a real checkpoint blob, returns its real
    /// sequence number for the caller to reference later (e.g. in an
    /// audit trail or a replay request).
    pub fn save(&self, agent_id: &str, data: serde_json::Value) -> u32 {
        self.store.add_checkpoint(agent_id, data)
    }

    pub fn latest(&self, agent_id: &str) -> Option<(u32, serde_json::Value)> {
        self.store.latest_checkpoint(agent_id)
    }

    pub fn count(&self, agent_id: &str) -> usize {
        self.store.get(agent_id).map(|r| r.checkpoints.len()).unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn save_and_retrieve_a_real_checkpoint() {
        let store = LifecycleStore::new();
        let checkpoint = AgentCheckpoint::new(&store);
        checkpoint.save("agent-1", serde_json::json!({"step": 1}));
        checkpoint.save("agent-1", serde_json::json!({"step": 2}));
        assert_eq!(checkpoint.count("agent-1"), 2);
        let (_, latest) = checkpoint.latest("agent-1").unwrap();
        assert_eq!(latest["step"], 2);
    }
}
