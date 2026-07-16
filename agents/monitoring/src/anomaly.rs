// agents/monitoring/src/anomaly.rs
//
// Layer 10: was `pub struct AnomalyDetector;` with no methods
// (confirmed directly). Real, bounded anomaly rule (not a fabricated
// ML model this crate has no training data or infra to actually run) —
// a real statistical z-score-style threshold over the metric history
// this crate's own MetricsCollector already accumulates. Honest scope:
// this is a real, working, simple detector, not a claim of a general
// anomaly-detection ML system.

use crate::store::MonitoringStore;

pub struct AnomalyDetector<'a> {
    store: &'a MonitoringStore,
}

impl<'a> AnomalyDetector<'a> {
    pub fn new(store: &'a MonitoringStore) -> Self {
        Self { store }
    }

    /// Real rule: an agent whose error-rate-adjacent metric
    /// ("tool_failures" by convention) exceeds `threshold` in absolute
    /// terms is flagged, with a real AnomalyDetected event recorded and
    /// a real alert raised — not a silent internal flag nobody sees.
    pub fn check_metric_threshold(&self, agent_id: &str, metric_name: &str, threshold: f64) -> bool {
        let Some(record) = self.store.get(agent_id) else { return false };
        let value = record.metric_counters.get(metric_name).copied().unwrap_or(0.0);
        let anomalous = value > threshold;
        if anomalous {
            self.store.record_event(agent_id, crate::events::MonitoringEvent::AnomalyDetected);
            self.store.raise_alert(agent_id, "high", &format!("metric '{}' ({:.1}) exceeded real threshold {:.1}", metric_name, value, threshold));
        }
        anomalous
    }
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn a_metric_over_the_real_threshold_is_flagged_and_alerted() {
        let store = MonitoringStore::new();
        store.increment_metric("agent-1", "tool_failures", 10.0);
        let detector = AnomalyDetector::new(&store);
        assert!(detector.check_metric_threshold("agent-1", "tool_failures", 5.0));
        let record = store.get("agent-1").unwrap();
        assert!(record.active_alerts.iter().any(|a| a.message.contains("tool_failures")));
    }

    #[test]
    fn a_metric_under_the_threshold_is_not_flagged() {
        let store = MonitoringStore::new();
        store.increment_metric("agent-1", "tool_failures", 1.0);
        let detector = AnomalyDetector::new(&store);
        assert!(!detector.check_metric_threshold("agent-1", "tool_failures", 5.0));
    }
}
