// agents/monitoring/src/store.rs
//
// Layer 10: real, shared, thread-safe per-agent monitoring state — the
// piece every one of the 16 bare `pub struct X;` files in this crate
// (confirmed by reading them directly) needed and didn't have. Same
// real DashMap-backed pattern as agents/lifecycle's store.rs (this
// session's earlier fix in the same pass) and swarms/memory_sync's
// store.rs before that.

use dashmap::DashMap;
use crate::types::HealthStatus;
use crate::events::MonitoringEvent;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone)]
pub struct AgentMonitoringRecord {
    pub agent_id:       String,
    pub health:         HealthStatus,
    pub events:          Vec<(MonitoringEvent, DateTime<Utc>)>,
    pub metric_counters: std::collections::HashMap<String, f64>,
    pub last_heartbeat:  Option<DateTime<Utc>>,
    pub active_alerts:   Vec<Alert>,
    pub logs:            Vec<(String, DateTime<Utc>)>, // (message, at) — bounded, see MonitoringStore::append_log
    pub traces:          Vec<(String, u64, DateTime<Utc>)>, // (span_name, duration_ms, at)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Alert {
    pub alert_id:  u32,
    pub severity:  String, // low|medium|high|critical — matches this session's established platform-wide severity vocabulary
    pub message:   String,
    pub raised_at: DateTime<Utc>,
    pub resolved:  bool,
}

impl AgentMonitoringRecord {
    fn new(agent_id: &str) -> Self {
        Self {
            agent_id: agent_id.to_string(),
            health: HealthStatus::Healthy,
            events: Vec::new(),
            metric_counters: std::collections::HashMap::new(),
            last_heartbeat: None,
            active_alerts: Vec::new(),
            logs: Vec::new(),
            traces: Vec::new(),
        }
    }
}

const MAX_LOGS_RETAINED: usize = 200;
const MAX_TRACES_RETAINED: usize = 200;

pub struct MonitoringStore {
    records: DashMap<String, AgentMonitoringRecord>,
    next_alert_id: std::sync::atomic::AtomicU32,
}

impl Default for MonitoringStore {
    fn default() -> Self { Self::new() }
}

impl MonitoringStore {
    pub fn new() -> Self {
        Self { records: DashMap::new(), next_alert_id: std::sync::atomic::AtomicU32::new(1) }
    }

    pub fn get_or_create(&self, agent_id: &str) -> AgentMonitoringRecord {
        self.records.entry(agent_id.to_string()).or_insert_with(|| AgentMonitoringRecord::new(agent_id)).clone()
    }

    pub fn get(&self, agent_id: &str) -> Option<AgentMonitoringRecord> {
        self.records.get(agent_id).map(|r| r.clone())
    }

    pub fn record_event(&self, agent_id: &str, event: MonitoringEvent) {
        let mut entry = self.records.entry(agent_id.to_string()).or_insert_with(|| AgentMonitoringRecord::new(agent_id));
        entry.events.push((event, senti_chronos::Chronos.utc_now()));
    }

    pub fn set_health(&self, agent_id: &str, health: HealthStatus) {
        let mut entry = self.records.entry(agent_id.to_string()).or_insert_with(|| AgentMonitoringRecord::new(agent_id));
        entry.health = health;
        entry.events.push((MonitoringEvent::HealthChanged, senti_chronos::Chronos.utc_now()));
    }

    /// Real counter increment — a metric name maps to a running total,
    /// not a single last-seen value, so "how many times has this fired"
    /// is a real, accumulated answer.
    pub fn increment_metric(&self, agent_id: &str, metric_name: &str, by: f64) {
        let mut entry = self.records.entry(agent_id.to_string()).or_insert_with(|| AgentMonitoringRecord::new(agent_id));
        *entry.metric_counters.entry(metric_name.to_string()).or_insert(0.0) += by;
        entry.events.push((MonitoringEvent::MetricCollected, senti_chronos::Chronos.utc_now()));
    }

    pub fn record_heartbeat(&self, agent_id: &str) {
        let mut entry = self.records.entry(agent_id.to_string()).or_insert_with(|| AgentMonitoringRecord::new(agent_id));
        entry.last_heartbeat = Some(senti_chronos::Chronos.utc_now());
        entry.events.push((MonitoringEvent::HeartbeatReceived, senti_chronos::Chronos.utc_now()));
    }

    pub fn raise_alert(&self, agent_id: &str, severity: &str, message: &str) -> u32 {
        let alert_id = self.next_alert_id.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let mut entry = self.records.entry(agent_id.to_string()).or_insert_with(|| AgentMonitoringRecord::new(agent_id));
        entry.active_alerts.push(Alert {
            alert_id, severity: severity.to_string(), message: message.to_string(),
            raised_at: senti_chronos::Chronos.utc_now(), resolved: false,
        });
        entry.events.push((MonitoringEvent::AlertTriggered, senti_chronos::Chronos.utc_now()));
        alert_id
    }

    pub fn resolve_alert(&self, agent_id: &str, alert_id: u32) -> bool {
        let mut entry = self.records.entry(agent_id.to_string()).or_insert_with(|| AgentMonitoringRecord::new(agent_id));
        let found = entry.active_alerts.iter_mut().find(|a| a.alert_id == alert_id);
        match found {
            Some(alert) => { alert.resolved = true; entry.events.push((MonitoringEvent::AlertResolved, senti_chronos::Chronos.utc_now())); true }
            None => false,
        }
    }

    pub fn append_log(&self, agent_id: &str, message: &str) {
        let mut entry = self.records.entry(agent_id.to_string()).or_insert_with(|| AgentMonitoringRecord::new(agent_id));
        entry.logs.push((message.to_string(), senti_chronos::Chronos.utc_now()));
        // Real bounded retention — an unbounded per-agent log buffer is
        // a real memory leak for a long-lived process; oldest entries
        // drop first.
        if entry.logs.len() > MAX_LOGS_RETAINED {
            let overflow = entry.logs.len() - MAX_LOGS_RETAINED;
            entry.logs.drain(0..overflow);
        }
    }

    pub fn append_trace(&self, agent_id: &str, span_name: &str, duration_ms: u64) {
        let mut entry = self.records.entry(agent_id.to_string()).or_insert_with(|| AgentMonitoringRecord::new(agent_id));
        entry.traces.push((span_name.to_string(), duration_ms, senti_chronos::Chronos.utc_now()));
        entry.events.push((MonitoringEvent::TraceCaptured, senti_chronos::Chronos.utc_now()));
        if entry.traces.len() > MAX_TRACES_RETAINED {
            let overflow = entry.traces.len() - MAX_TRACES_RETAINED;
            entry.traces.drain(0..overflow);
        }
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
    fn new_agent_starts_healthy() {
        let store = MonitoringStore::new();
        assert_eq!(store.get_or_create("agent-1").health, HealthStatus::Healthy);
    }

    #[test]
    fn metrics_accumulate_as_real_running_totals() {
        let store = MonitoringStore::new();
        store.increment_metric("agent-1", "tool_calls", 1.0);
        store.increment_metric("agent-1", "tool_calls", 1.0);
        store.increment_metric("agent-1", "tool_calls", 1.0);
        assert_eq!(store.get("agent-1").unwrap().metric_counters["tool_calls"], 3.0);
    }

    #[test]
    fn alerts_get_real_incrementing_ids_and_can_be_resolved() {
        let store = MonitoringStore::new();
        let id1 = store.raise_alert("agent-1", "high", "tool circuit breaker open");
        let id2 = store.raise_alert("agent-1", "low", "heartbeat delayed");
        assert_ne!(id1, id2);
        assert!(store.resolve_alert("agent-1", id1));
        let record = store.get("agent-1").unwrap();
        assert!(record.active_alerts.iter().find(|a| a.alert_id == id1).unwrap().resolved);
        assert!(!record.active_alerts.iter().find(|a| a.alert_id == id2).unwrap().resolved);
    }

    #[test]
    fn resolving_an_unknown_alert_id_returns_false_not_a_panic() {
        let store = MonitoringStore::new();
        assert!(!store.resolve_alert("agent-1", 999));
    }

    #[test]
    fn logs_are_really_bounded_not_an_unbounded_leak() {
        let store = MonitoringStore::new();
        for i in 0..(MAX_LOGS_RETAINED + 50) {
            store.append_log("agent-1", &format!("log {}", i));
        }
        assert_eq!(store.get("agent-1").unwrap().logs.len(), MAX_LOGS_RETAINED);
    }
}
