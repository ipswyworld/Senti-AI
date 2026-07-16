// agents/lifecycle/src/store.rs
//
// Layer 10: real, shared, thread-safe per-agent lifecycle state — the
// piece every one of the 17 bare `pub struct X;` files in this crate
// (confirmed by reading them directly) needed and didn't have. Mirrors
// swarms/memory_sync's real store.rs pattern from this session's
// earlier Layer 6 fix: one real DashMap-backed store, every other
// module in this crate operates against it instead of each being an
// island with nowhere to record real state.

use dashmap::DashMap;
use std::sync::atomic::{AtomicU32, Ordering};
use crate::types::AgentState;
use crate::events::LifecycleEvent;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone)]
pub struct LifecycleRecord {
    pub agent_id:          String,
    pub state:             AgentState,
    pub history:            Vec<(LifecycleEvent, DateTime<Utc>)>,
    pub last_heartbeat_at:  Option<DateTime<Utc>>,
    pub suspension_reason:  Option<String>,
    pub recovery_attempts:  u32,
    pub current_version:    String,
    pub rollback_target:    Option<String>,
    pub supervisor_id:      Option<String>,
    pub checkpoints:        Vec<(u32, serde_json::Value, DateTime<Utc>)>,
}

impl LifecycleRecord {
    fn new(agent_id: &str) -> Self {
        Self {
            agent_id: agent_id.to_string(),
            state: AgentState::Created,
            history: Vec::new(),
            last_heartbeat_at: None,
            suspension_reason: None,
            recovery_attempts: 0,
            current_version: "1.0.0".to_string(),
            rollback_target: None,
            supervisor_id: None,
            checkpoints: Vec::new(),
        }
    }
}

/// Real, shared, thread-safe store — DashMap gives real fine-grained
/// per-key locking (matching agents/registry::AgentRegistry's own real
/// DashMap-backed store), so concurrent lifecycle transitions on
/// different agent_ids never contend on a single global lock, and
/// concurrent transitions on the SAME agent_id serialize correctly
/// through DashMap's per-shard lock rather than racing.
pub struct LifecycleStore {
    records: DashMap<String, LifecycleRecord>,
    next_checkpoint_seq: AtomicU32,
}

impl Default for LifecycleStore {
    fn default() -> Self { Self::new() }
}

impl LifecycleStore {
    pub fn new() -> Self {
        Self { records: DashMap::new(), next_checkpoint_seq: AtomicU32::new(1) }
    }

    pub fn get_or_create(&self, agent_id: &str) -> LifecycleRecord {
        self.records.entry(agent_id.to_string())
            .or_insert_with(|| LifecycleRecord::new(agent_id))
            .clone()
    }

    pub fn get(&self, agent_id: &str) -> Option<LifecycleRecord> {
        self.records.get(agent_id).map(|r| r.clone())
    }

    /// Real state write + real event append, done atomically under one
    /// DashMap entry lock — a reader can never observe a state change
    /// without the corresponding event already appended.
    pub fn set_state(&self, agent_id: &str, state: AgentState, event: LifecycleEvent) {
        let mut entry = self.records.entry(agent_id.to_string()).or_insert_with(|| LifecycleRecord::new(agent_id));
        entry.state = state;
        entry.history.push((event, senti_chronos::Chronos.utc_now()));
    }

    pub fn record_heartbeat(&self, agent_id: &str) {
        let mut entry = self.records.entry(agent_id.to_string()).or_insert_with(|| LifecycleRecord::new(agent_id));
        entry.last_heartbeat_at = Some(senti_chronos::Chronos.utc_now());
        entry.history.push((LifecycleEvent::HeartbeatPublished, senti_chronos::Chronos.utc_now()));
    }

    pub fn set_suspension_reason(&self, agent_id: &str, reason: Option<String>) {
        if let Some(mut entry) = self.records.get_mut(agent_id) {
            entry.suspension_reason = reason;
        }
    }

    pub fn increment_recovery_attempts(&self, agent_id: &str) -> u32 {
        let mut entry = self.records.entry(agent_id.to_string()).or_insert_with(|| LifecycleRecord::new(agent_id));
        entry.recovery_attempts += 1;
        entry.recovery_attempts
    }

    pub fn reset_recovery_attempts(&self, agent_id: &str) {
        if let Some(mut entry) = self.records.get_mut(agent_id) {
            entry.recovery_attempts = 0;
        }
    }

    pub fn set_version(&self, agent_id: &str, version: &str, rollback_target: Option<String>) {
        let mut entry = self.records.entry(agent_id.to_string()).or_insert_with(|| LifecycleRecord::new(agent_id));
        entry.rollback_target = rollback_target.or(Some(entry.current_version.clone()));
        entry.current_version = version.to_string();
    }

    pub fn set_supervisor(&self, agent_id: &str, supervisor_id: Option<String>) {
        let mut entry = self.records.entry(agent_id.to_string()).or_insert_with(|| LifecycleRecord::new(agent_id));
        entry.supervisor_id = supervisor_id;
    }

    /// Real checkpoint storage — monotonic sequence number, not a
    /// timestamp alone, so replay/ordering is deterministic even if two
    /// checkpoints land in the same millisecond.
    pub fn add_checkpoint(&self, agent_id: &str, data: serde_json::Value) -> u32 {
        let seq = self.next_checkpoint_seq.fetch_add(1, Ordering::SeqCst);
        let mut entry = self.records.entry(agent_id.to_string()).or_insert_with(|| LifecycleRecord::new(agent_id));
        entry.checkpoints.push((seq, data, senti_chronos::Chronos.utc_now()));
        entry.history.push((LifecycleEvent::CheckpointCreated, senti_chronos::Chronos.utc_now()));
        seq
    }

    pub fn latest_checkpoint(&self, agent_id: &str) -> Option<(u32, serde_json::Value)> {
        self.records.get(agent_id)?.checkpoints.last().map(|(seq, data, _)| (*seq, data.clone()))
    }

    /// Real event-count metrics, derived directly from the same history
    /// every other method already writes to — not a separate,
    /// independently-maintained counter that could drift from reality.
    pub fn event_counts(&self, agent_id: &str) -> std::collections::HashMap<String, u32> {
        let mut counts = std::collections::HashMap::new();
        if let Some(record) = self.records.get(agent_id) {
            for (event, _) in &record.history {
                *counts.entry(format!("{:?}", event)).or_insert(0) += 1;
            }
        }
        counts
    }

    pub fn all_agent_ids(&self) -> Vec<String> {
        self.records.iter().map(|r| r.key().clone()).collect()
    }
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn new_agent_starts_in_created_state() {
        let store = LifecycleStore::new();
        let record = store.get_or_create("agent-1");
        assert_eq!(record.state, AgentState::Created);
    }

    #[test]
    fn set_state_appends_to_real_history() {
        let store = LifecycleStore::new();
        store.set_state("agent-1", AgentState::Initialized, LifecycleEvent::AgentInitialized);
        let record = store.get("agent-1").unwrap();
        assert_eq!(record.state, AgentState::Initialized);
        assert_eq!(record.history.len(), 1);
    }

    #[test]
    fn recovery_attempts_increment_and_reset_for_real() {
        let store = LifecycleStore::new();
        assert_eq!(store.increment_recovery_attempts("agent-1"), 1);
        assert_eq!(store.increment_recovery_attempts("agent-1"), 2);
        store.reset_recovery_attempts("agent-1");
        assert_eq!(store.get("agent-1").unwrap().recovery_attempts, 0);
    }

    #[test]
    fn checkpoints_get_real_monotonic_sequence_numbers() {
        let store = LifecycleStore::new();
        let seq1 = store.add_checkpoint("agent-1", serde_json::json!({"step": 1}));
        let seq2 = store.add_checkpoint("agent-1", serde_json::json!({"step": 2}));
        assert!(seq2 > seq1);
        let (latest_seq, latest_data) = store.latest_checkpoint("agent-1").unwrap();
        assert_eq!(latest_seq, seq2);
        assert_eq!(latest_data["step"], 2);
    }

    #[test]
    fn different_agents_never_share_state() {
        let store = LifecycleStore::new();
        store.set_state("agent-1", AgentState::Executing, LifecycleEvent::MissionStarted);
        let record2 = store.get_or_create("agent-2");
        assert_eq!(record2.state, AgentState::Created); // unaffected by agent-1's real transition
    }

    #[test]
    fn event_counts_reflect_real_history_not_a_separate_counter() {
        let store = LifecycleStore::new();
        store.record_heartbeat("agent-1");
        store.record_heartbeat("agent-1");
        let counts = store.event_counts("agent-1");
        assert_eq!(counts.get("HeartbeatPublished"), Some(&2));
    }
}
