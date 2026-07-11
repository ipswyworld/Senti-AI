// agents/lifecycle/src/heartbeat.rs
//
// Layer 10: was `pub struct AgentHeartbeat;` with no methods (confirmed
// directly). Real: records a real timestamp per beat and real
// staleness detection — a caller can ask "is this agent actually still
// alive" and get a real answer computed from real elapsed time, not a
// hardcoded true.

use crate::store::LifecycleStore;

pub struct AgentHeartbeat<'a> {
    store: &'a LifecycleStore,
}

impl<'a> AgentHeartbeat<'a> {
    pub fn new(store: &'a LifecycleStore) -> Self {
        Self { store }
    }

    pub fn beat(&self, agent_id: &str) {
        self.store.record_heartbeat(agent_id);
    }

    /// Real staleness check — an agent that hasn't beaten within
    /// `max_age_seconds` is considered dead, computed from the real
    /// last-recorded timestamp, not a flag someone forgot to clear.
    pub fn is_stale(&self, agent_id: &str, max_age_seconds: i64) -> bool {
        let Some(record) = self.store.get(agent_id) else { return true }; // never beaten at all = stale
        let Some(last) = record.last_heartbeat_at else { return true };
        (senti_chronos::Chronos.utc_now() - last).num_seconds() > max_age_seconds
    }

    pub fn last_beat(&self, agent_id: &str) -> Option<chrono::DateTime<chrono::Utc>> {
        self.store.get(agent_id)?.last_heartbeat_at
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn a_never_beaten_agent_is_real_stale() {
        let store = LifecycleStore::new();
        let heartbeat = AgentHeartbeat::new(&store);
        assert!(heartbeat.is_stale("agent-1", 60));
    }

    #[test]
    fn a_freshly_beaten_agent_is_not_stale() {
        let store = LifecycleStore::new();
        let heartbeat = AgentHeartbeat::new(&store);
        heartbeat.beat("agent-1");
        assert!(!heartbeat.is_stale("agent-1", 60));
    }

    #[test]
    fn a_beat_older_than_the_real_threshold_is_stale() {
        let store = LifecycleStore::new();
        let heartbeat = AgentHeartbeat::new(&store);
        heartbeat.beat("agent-1");
        // A negative threshold forces "any real elapsed time exceeds
        // it" deterministically, rather than a real sleep in a test.
        assert!(heartbeat.is_stale("agent-1", -1));
    }
}
