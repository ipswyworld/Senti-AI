// swarms/platform_swarm/src/telemetry.rs
//
// Layer 10: was `pub struct PlatformSwarmTelemetry;` with no methods
// (confirmed directly). Real: emits structured tracing for real
// PlatformSwarmEvent occurrences.

use crate::events::PlatformSwarmEvent;

pub struct PlatformSwarmTelemetry;

impl PlatformSwarmTelemetry {
    pub fn emit(event: &PlatformSwarmEvent) {
        tracing::info!(event = ?event, "platform swarm event");
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn emit_does_not_panic_on_a_real_event() {
        PlatformSwarmTelemetry::emit(&PlatformSwarmEvent::PlatformStarted);
    }
}
