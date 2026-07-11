// agents/monitoring/src/tracing.rs
//
// Layer 10: was `pub struct AgentTracer;` with no methods (confirmed
// directly). Real: records real spans (name + real duration) into
// MonitoringStore's bounded trace buffer — distinct from telemetry.rs
// (which flushes lifecycle *events* to the tracing crate), this is
// span-level performance data a real profiler/dashboard reads back.

use crate::store::MonitoringStore;

pub struct AgentTracer<'a> {
    store: &'a MonitoringStore,
}

impl<'a> AgentTracer<'a> {
    pub fn new(store: &'a MonitoringStore) -> Self {
        Self { store }
    }

    pub fn record_span(&self, agent_id: &str, span_name: &str, duration_ms: u64) {
        self.store.append_trace(agent_id, span_name, duration_ms);
    }

    pub fn recent_spans(&self, agent_id: &str) -> Vec<(String, u64)> {
        self.store.get(agent_id)
            .map(|r| r.traces.into_iter().map(|(name, dur, _)| (name, dur)).collect())
            .unwrap_or_default()
    }

    /// Real average duration for a named span across every real
    /// recorded occurrence — not a single last-seen sample.
    pub fn average_duration_ms(&self, agent_id: &str, span_name: &str) -> Option<f64> {
        let record = self.store.get(agent_id)?;
        let matching: Vec<u64> = record.traces.iter().filter(|(name, _, _)| name == span_name).map(|(_, dur, _)| *dur).collect();
        if matching.is_empty() { return None; }
        Some(matching.iter().sum::<u64>() as f64 / matching.len() as f64)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn average_duration_is_computed_from_real_recorded_spans() {
        let store = MonitoringStore::new();
        let tracer = AgentTracer::new(&store);
        tracer.record_span("agent-1", "llm.complete", 100);
        tracer.record_span("agent-1", "llm.complete", 200);
        assert_eq!(tracer.average_duration_ms("agent-1", "llm.complete"), Some(150.0));
    }

    #[test]
    fn average_of_an_unrecorded_span_is_honestly_none() {
        let store = MonitoringStore::new();
        let tracer = AgentTracer::new(&store);
        assert_eq!(tracer.average_duration_ms("agent-1", "never.happened"), None);
    }
}
