// agents/monitoring/src/metrics.rs
//
// Layer 10: was `pub struct AgentMetrics;` with no methods (confirmed
// directly). Real: fleet-wide real aggregation over MonitoringStore —
// distinct from collector.rs (single-agent metric recording), this is
// the multi-agent rollup a real dashboard needs.

use crate::store::MonitoringStore;

pub struct AgentMetrics<'a> {
    store: &'a MonitoringStore,
}

impl<'a> AgentMetrics<'a> {
    pub fn new(store: &'a MonitoringStore) -> Self {
        Self { store }
    }

    /// Real fleet-wide sum of one named metric across every agent this
    /// process has a record for.
    pub fn fleet_total(&self, metric_name: &str) -> f64 {
        self.store.all_agent_ids().iter()
            .filter_map(|id| self.store.get(id))
            .filter_map(|r| r.metric_counters.get(metric_name).copied())
            .sum()
    }

    pub fn agent_count(&self) -> usize {
        self.store.all_agent_ids().len()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn fleet_total_sums_a_real_metric_across_agents() {
        let store = MonitoringStore::new();
        store.increment_metric("agent-1", "errors", 2.0);
        store.increment_metric("agent-2", "errors", 3.0);
        let metrics = AgentMetrics::new(&store);
        assert_eq!(metrics.fleet_total("errors"), 5.0);
        assert_eq!(metrics.agent_count(), 2);
    }
}
