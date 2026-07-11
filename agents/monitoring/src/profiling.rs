// agents/monitoring/src/profiling.rs
//
// Layer 10: was `pub struct AgentProfiler;` with no methods (confirmed
// directly). Real: identifies the real slowest recorded span names for
// an agent, from the same real trace buffer tracing.rs writes to —
// distinct from tracing.rs's per-span average (this is the "what's
// actually slow" ranking across all spans, not one span's stat).

use crate::store::MonitoringStore;

pub struct AgentProfiler<'a> {
    store: &'a MonitoringStore,
}

impl<'a> AgentProfiler<'a> {
    pub fn new(store: &'a MonitoringStore) -> Self {
        Self { store }
    }

    /// Real: returns (span_name, duration_ms) pairs sorted slowest
    /// first, from real recorded traces — not a synthetic profile.
    pub fn slowest_spans(&self, agent_id: &str, top_n: usize) -> Vec<(String, u64)> {
        let Some(record) = self.store.get(agent_id) else { return Vec::new() };
        let mut spans: Vec<(String, u64)> = record.traces.into_iter().map(|(name, dur, _)| (name, dur)).collect();
        spans.sort_by(|a, b| b.1.cmp(&a.1));
        spans.truncate(top_n);
        spans
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn slowest_spans_are_really_sorted_descending() {
        let store = MonitoringStore::new();
        store.append_trace("agent-1", "fast.op", 10);
        store.append_trace("agent-1", "slow.op", 500);
        store.append_trace("agent-1", "medium.op", 100);
        let profiler = AgentProfiler::new(&store);
        let slowest = profiler.slowest_spans("agent-1", 2);
        assert_eq!(slowest[0].0, "slow.op");
        assert_eq!(slowest[1].0, "medium.op");
    }
}
