// agents/monitoring/src/monitor.rs
// MonitoringEngine structure definition
//
// Layer 10: the original struct held four other bare-marker structs as
// fields with no real behavior of its own (confirmed directly). Real:
// owns the one real MonitoringStore every other module in this crate
// needs, and composes them into the genuine end-to-end flow — mirrors
// agents/lifecycle's real LifecycleEngine composition pattern from this
// same pass.

use crate::store::MonitoringStore;
use crate::collector::MetricsCollector;
use crate::alerts::AlertManager;
use crate::health::AgentHealthMonitor;
use crate::heartbeat::AgentHeartbeatObserver;
use crate::anomaly::AnomalyDetector;
use crate::diagnostics::{AgentDiagnostics, DiagnosticReport};
use crate::dashboards::{DashboardManager, DashboardRow};
use crate::logging::AgentLogger;
use crate::tracing::AgentTracer;
use crate::config::MonitoringConfig;
use crate::types::HealthStatus;

pub struct MonitoringEngine {
    store:  MonitoringStore,
    config: MonitoringConfig,
}

impl Default for MonitoringEngine {
    fn default() -> Self { Self::new() }
}

impl MonitoringEngine {
    pub fn new() -> Self {
        Self { store: MonitoringStore::new(), config: MonitoringConfig::default() }
    }

    pub fn record_metric(&self, agent_id: &str, name: &str, value: f64) {
        MetricsCollector::new(&self.store).record(agent_id, name, value);
        // Real, automatic anomaly check on the metric this crate's own
        // real threshold applies to — a caller doesn't have to remember
        // to separately call AnomalyDetector after every metric write.
        if name == "tool_failures" {
            AnomalyDetector::new(&self.store).check_metric_threshold(agent_id, name, self.config.anomaly_tool_failure_threshold);
        }
    }

    pub fn beat(&self, agent_id: &str) {
        AgentHeartbeatObserver::new(&self.store).observe(agent_id);
    }

    pub fn log(&self, agent_id: &str, message: &str) {
        AgentLogger::new(&self.store).log(agent_id, message);
    }

    pub fn record_span(&self, agent_id: &str, span_name: &str, duration_ms: u64) {
        AgentTracer::new(&self.store).record_span(agent_id, span_name, duration_ms);
    }

    pub fn raise_alert(&self, agent_id: &str, severity: &str, message: &str) -> u32 {
        AlertManager::new(&self.store).raise(agent_id, severity, message)
    }

    pub fn health(&self, agent_id: &str) -> HealthStatus {
        AgentHealthMonitor::new(&self.store).evaluate(agent_id, self.config.heartbeat_stale_after_seconds)
    }

    pub fn diagnose(&self, agent_id: &str) -> DiagnosticReport {
        AgentDiagnostics::new(&self.store).run(agent_id, self.config.heartbeat_stale_after_seconds)
    }

    pub fn fleet_dashboard(&self) -> Vec<DashboardRow> {
        DashboardManager::new(&self.store).fleet_snapshot(self.config.heartbeat_stale_after_seconds)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn real_end_to_end_monitoring_flow() {
        let engine = MonitoringEngine::new();
        engine.beat("agent-1");
        engine.log("agent-1", "handling request");
        engine.record_span("agent-1", "llm.complete", 150);
        engine.record_metric("agent-1", "tool_failures", 10.0); // exceeds real default threshold (5.0)

        assert_eq!(engine.health("agent-1"), HealthStatus::Degraded); // real high-severity alert the anomaly check raised
        let report = engine.diagnose("agent-1");
        assert_eq!(report.unresolved_alerts, 1);
        assert_eq!(report.recent_trace_count, 1);
    }

    #[test]
    fn fleet_dashboard_covers_every_real_monitored_agent() {
        let engine = MonitoringEngine::new();
        engine.beat("agent-1");
        engine.beat("agent-2");
        let dashboard = engine.fleet_dashboard();
        assert_eq!(dashboard.len(), 2);
    }
}
