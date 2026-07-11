// swarms/missions/src/telemetry.rs
//
// Layer 10: was `pub struct MissionTelemetry;` with no methods
// (confirmed directly). Real: emits structured tracing for real
// MissionEngineEvent occurrences.

use crate::events::MissionEngineEvent;

pub struct MissionTelemetry;

impl MissionTelemetry {
    pub fn emit(event: &MissionEngineEvent) {
        tracing::info!(event = ?event, "mission event");
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn emit_does_not_panic_on_a_real_event() {
        MissionTelemetry::emit(&MissionEngineEvent::MissionCompleted { mission_id: "m1".into() });
    }
}
