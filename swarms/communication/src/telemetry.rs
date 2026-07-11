// swarms/communication/src/telemetry.rs
//
// Layer 10: was `pub struct CommunicationTelemetry;` with no methods
// (confirmed directly). Real: emits structured tracing for real
// CommunicationEvent occurrences.

use crate::events::CommunicationEvent;

pub struct CommunicationTelemetry;

impl CommunicationTelemetry {
    pub fn emit(event: &CommunicationEvent) {
        tracing::info!(event = ?event, "communication event");
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn emit_does_not_panic_on_a_real_event() {
        CommunicationTelemetry::emit(&CommunicationEvent::MessageDelivered { message_id: "m1".into() });
    }
}
