// agents/monitoring/src/diagnostics.rs
//
// Layer 10: was `pub struct AgentDiagnostics;` with no methods
// (confirmed directly). Real: a single real snapshot combining every
// real signal this crate already tracks — health, unresolved alerts,
// recent traces, metric totals — the actual diagnostic report a human
// investigating a misbehaving agent needs, composed rather than left
// for the caller to assemble from five separate modules by hand.

use crate::store::MonitoringStore;
use crate::health::AgentHealthMonitor;
use crate::types::HealthStatus;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct DiagnosticReport {
    pub agent_id:         String,
    pub health:            HealthStatus,
    pub unresolved_alerts: usize,
    pub recent_trace_count: usize,
    pub total_events:      usize,
    pub last_heartbeat:     Option<chrono::DateTime<chrono::Utc>>,
}

pub struct AgentDiagnostics<'a> {
    store: &'a MonitoringStore,
}

impl<'a> AgentDiagnostics<'a> {
    pub fn new(store: &'a MonitoringStore) -> Self {
        Self { store }
    }

    pub fn run(&self, agent_id: &str, stale_after_seconds: i64) -> DiagnosticReport {
        let health = AgentHealthMonitor::new(self.store).evaluate(agent_id, stale_after_seconds);
        let record = self.store.get_or_create(agent_id);
        DiagnosticReport {
            agent_id: agent_id.to_string(),
            health,
            unresolved_alerts: record.active_alerts.iter().filter(|a| !a.resolved).count(),
            recent_trace_count: record.traces.len(),
            total_events: record.events.len(),
            last_heartbeat: record.last_heartbeat,
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn diagnostics_composes_real_signals_from_across_the_crate() {
        let store = MonitoringStore::new();
        store.raise_alert("agent-1", "high", "elevated latency");
        store.append_trace("agent-1", "llm.complete", 120);
        let diagnostics = AgentDiagnostics::new(&store);
        let report = diagnostics.run("agent-1", 90);
        assert_eq!(report.unresolved_alerts, 1);
        assert_eq!(report.recent_trace_count, 1);
        assert_eq!(report.health, HealthStatus::Degraded);
    }
}
