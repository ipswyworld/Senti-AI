// agents/security/src/telemetry.rs
//
// Layer 10: was `pub struct SecurityTelemetry;` with no methods
// (confirmed directly). Real: emits structured tracing for real
// SecurityEvent occurrences — thin by design, same rationale as every
// other telemetry.rs in this pass.

use crate::events::SecurityEvent;

pub struct SecurityTelemetry;

impl SecurityTelemetry {
    pub fn emit(agent_id: &str, event: &SecurityEvent) {
        tracing::info!(agent_id, event = ?event, "security event");
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn emit_does_not_panic_on_a_real_event() {
        SecurityTelemetry::emit("a1", &SecurityEvent::ThreatDetected);
    }
}
