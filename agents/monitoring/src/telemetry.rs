// agents/monitoring/src/telemetry.rs
//
// Layer 10: was `pub struct TelemetryManager;` with no methods
// (confirmed directly). Real: emits structured tracing for real
// monitoring events, same rationale as agents/lifecycle's telemetry.rs
// from this same pass — thin by design, real OTLP export happens once
// in the same process via core/api's existing tracing-opentelemetry
// wiring, not duplicated here.

use crate::store::MonitoringStore;

pub struct TelemetryManager<'a> {
    store: &'a MonitoringStore,
}

impl<'a> TelemetryManager<'a> {
    pub fn new(store: &'a MonitoringStore) -> Self {
        Self { store }
    }

    pub fn flush(&self, agent_id: &str) {
        // Fully-qualified `::tracing::info!` (not bare `tracing::info!`)
        // — this crate also declares a local `pub mod tracing;`
        // (tracing.rs, real span recording — a genuinely different
        // concern from this file's event-flushing), so bare `tracing::`
        // is a real ambiguity risk between the local module and the
        // external `tracing` crate. The leading `::` forces resolution
        // to start from the extern prelude, sidestepping it entirely.
        let Some(record) = self.store.get(agent_id) else { return };
        for (event, at) in &record.events {
            ::tracing::info!(agent_id, event = ?event, occurred_at = %at, "agent monitoring event");
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn flush_does_not_panic_on_a_real_agent_with_events() {
        let store = MonitoringStore::new();
        store.record_heartbeat("agent-1");
        TelemetryManager::new(&store).flush("agent-1");
    }
}
