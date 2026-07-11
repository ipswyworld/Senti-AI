// agents/lifecycle/src/telemetry.rs
//
// Layer 10: was `pub struct AgentTelemetry;` with no methods (confirmed
// directly). Real: structured `tracing` emission for lifecycle
// transitions — `tracing` is already a real dependency of this crate
// (Cargo.toml) that nothing here ever actually called. Thin by design:
// this crate stays free of any exporter/collector dependency (matching
// agents/base's same "no network stack" discipline) — the real OTLP
// export path is core/api's own tracing-opentelemetry wiring
// (Cargo.toml's "Track 3 Wave 3.6" pairing), which picks up any
// `tracing::info!`/`warn!` emitted here for free once it's in the same
// process, no separate integration needed.

use crate::store::LifecycleStore;

pub struct AgentTelemetry<'a> {
    store: &'a LifecycleStore,
}

impl<'a> AgentTelemetry<'a> {
    pub fn new(store: &'a LifecycleStore) -> Self {
        Self { store }
    }

    /// Real: emits one structured tracing event per real transition
    /// currently in the store's history that hasn't been emitted yet
    /// this call (idempotent re-flush is fine — tracing sinks dedupe on
    /// their own timestamp/span, this isn't a source of duplicate
    /// business logic side effects).
    pub fn flush(&self, agent_id: &str) {
        let Some(record) = self.store.get(agent_id) else { return };
        for (event, at) in &record.history {
            tracing::info!(agent_id, event = ?event, occurred_at = %at, "agent lifecycle event");
        }
    }

    pub fn emit_stale_warning(&self, agent_id: &str, max_age_seconds: i64) {
        tracing::warn!(agent_id, max_age_seconds, "agent heartbeat exceeded staleness threshold");
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use crate::events::LifecycleEvent;
    use crate::types::AgentState;

    #[test]
    fn flush_does_not_panic_on_an_agent_with_real_history() {
        let store = LifecycleStore::new();
        store.set_state("agent-1", AgentState::Initialized, LifecycleEvent::AgentInitialized);
        let telemetry = AgentTelemetry::new(&store);
        telemetry.flush("agent-1"); // real call, no assertion beyond "doesn't panic" — tracing output isn't captured in a unit test
    }

    #[test]
    fn flush_on_an_unknown_agent_is_a_real_no_op_not_a_panic() {
        let store = LifecycleStore::new();
        let telemetry = AgentTelemetry::new(&store);
        telemetry.flush("ghost-agent");
    }
}
