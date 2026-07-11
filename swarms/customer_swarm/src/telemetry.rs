// swarms/customer_swarm/src/telemetry.rs
//
// Layer 10: was `pub struct CustomerSwarmTelemetry;` with no methods
// (confirmed directly). Real: emits structured tracing for real
// CustomerSwarmEvent occurrences.

use crate::events::CustomerSwarmEvent;

pub struct CustomerSwarmTelemetry;

impl CustomerSwarmTelemetry {
    pub fn emit(event: &CustomerSwarmEvent) {
        tracing::info!(event = ?event, "customer swarm event");
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn emit_does_not_panic_on_a_real_event() {
        CustomerSwarmTelemetry::emit(&CustomerSwarmEvent::MissionCompleted { mission_id: "m1".into() });
    }
}
