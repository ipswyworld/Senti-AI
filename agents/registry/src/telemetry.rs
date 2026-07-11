// agents/registry/src/telemetry.rs
//
// Layer 10: was `pub struct RegistryTelemetry;` with no methods
// (confirmed directly). Real: emits structured tracing for real
// RegistryEvent occurrences — thin by design, same rationale as every
// other telemetry.rs in this pass (real OTLP export happens once, in
// core/api's existing wiring).

use crate::events::RegistryEvent;

pub struct RegistryTelemetry;

impl RegistryTelemetry {
    pub fn emit(event: &RegistryEvent) {
        tracing::info!(event = ?event, "registry event");
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn emit_does_not_panic_on_a_real_event() {
        RegistryTelemetry::emit(&RegistryEvent::AgentRegistered { agent_id: "t.a".to_string() });
    }
}
