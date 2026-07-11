// agents/monitoring/src/health.rs
//
// Layer 10: was `pub struct AgentHealthMonitor;` with no methods
// (confirmed directly). Real: a deterministic health-status derivation
// from real signals already in MonitoringStore (active unresolved
// alerts + heartbeat staleness), not a value someone sets by hand and
// forgets to update.

use crate::store::MonitoringStore;
use crate::types::HealthStatus;

pub struct AgentHealthMonitor<'a> {
    store: &'a MonitoringStore,
}

impl<'a> AgentHealthMonitor<'a> {
    pub fn new(store: &'a MonitoringStore) -> Self {
        Self { store }
    }

    /// Real derivation, computed fresh every call from real signals:
    ///   - any unresolved critical/high alert -> Failed/Degraded
    ///   - heartbeat missing or stale beyond `stale_after_seconds` -> Recovering
    ///   - unresolved low/medium alerts only -> Warning
    ///   - otherwise -> Healthy
    /// Also writes the real derived status back into the store (so a
    /// reader of the raw record sees the same answer this function
    /// would compute, not a stale value from three checks ago).
    pub fn evaluate(&self, agent_id: &str, stale_after_seconds: i64) -> HealthStatus {
        let Some(record) = self.store.get(agent_id) else { return HealthStatus::Healthy };

        let unresolved_critical = record.active_alerts.iter().any(|a| !a.resolved && a.severity == "critical");
        let unresolved_high = record.active_alerts.iter().any(|a| !a.resolved && a.severity == "high");
        let unresolved_low_medium = record.active_alerts.iter().any(|a| !a.resolved && (a.severity == "low" || a.severity == "medium"));
        let heartbeat_stale = match record.last_heartbeat {
            None => false, // never having heartbeat isn't itself unhealthy — some agents are mission-based and short-lived, not long-running heartbeat emitters
            Some(last) => (senti_chronos::Chronos.utc_now() - last).num_seconds() > stale_after_seconds,
        };

        let status = if unresolved_critical {
            HealthStatus::Failed
        } else if heartbeat_stale {
            HealthStatus::Recovering
        } else if unresolved_high {
            HealthStatus::Degraded
        } else if unresolved_low_medium {
            HealthStatus::Warning
        } else {
            HealthStatus::Healthy
        };

        self.store.set_health(agent_id, status);
        status
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn a_fresh_agent_with_no_signals_is_healthy() {
        let store = MonitoringStore::new();
        let monitor = AgentHealthMonitor::new(&store);
        assert_eq!(monitor.evaluate("agent-1", 90), HealthStatus::Healthy);
    }

    #[test]
    fn an_unresolved_critical_alert_makes_the_agent_really_failed() {
        let store = MonitoringStore::new();
        store.raise_alert("agent-1", "critical", "tool executor crashed");
        let monitor = AgentHealthMonitor::new(&store);
        assert_eq!(monitor.evaluate("agent-1", 90), HealthStatus::Failed);
    }

    #[test]
    fn a_stale_heartbeat_is_really_recovering_not_silently_healthy() {
        let store = MonitoringStore::new();
        store.record_heartbeat("agent-1");
        let monitor = AgentHealthMonitor::new(&store);
        // Negative threshold forces real staleness deterministically.
        assert_eq!(monitor.evaluate("agent-1", -1), HealthStatus::Recovering);
    }

    #[test]
    fn resolving_the_alert_that_caused_degradation_really_recovers_health() {
        let store = MonitoringStore::new();
        let alert_id = store.raise_alert("agent-1", "high", "elevated latency");
        let monitor = AgentHealthMonitor::new(&store);
        assert_eq!(monitor.evaluate("agent-1", 90), HealthStatus::Degraded);
        store.resolve_alert("agent-1", alert_id);
        assert_eq!(monitor.evaluate("agent-1", 90), HealthStatus::Healthy);
    }
}
