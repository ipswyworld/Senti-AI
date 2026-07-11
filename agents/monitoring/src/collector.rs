// agents/monitoring/src/collector.rs
//
// Layer 10: was `pub struct MetricsCollector;` with no methods
// (confirmed directly). Real: thin, purpose-named wrapper over
// MonitoringStore's real metric counters.

use crate::store::MonitoringStore;

pub struct MetricsCollector<'a> {
    store: &'a MonitoringStore,
}

impl<'a> MetricsCollector<'a> {
    pub fn new(store: &'a MonitoringStore) -> Self {
        Self { store }
    }

    pub fn record(&self, agent_id: &str, metric_name: &str, value: f64) {
        self.store.increment_metric(agent_id, metric_name, value);
    }

    pub fn value_of(&self, agent_id: &str, metric_name: &str) -> f64 {
        self.store.get(agent_id).and_then(|r| r.metric_counters.get(metric_name).copied()).unwrap_or(0.0)
    }

    pub fn all_metrics(&self, agent_id: &str) -> std::collections::HashMap<String, f64> {
        self.store.get(agent_id).map(|r| r.metric_counters).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn record_and_read_a_real_accumulated_metric() {
        let store = MonitoringStore::new();
        let collector = MetricsCollector::new(&store);
        collector.record("agent-1", "llm_calls", 1.0);
        collector.record("agent-1", "llm_calls", 1.0);
        assert_eq!(collector.value_of("agent-1", "llm_calls"), 2.0);
    }
}
