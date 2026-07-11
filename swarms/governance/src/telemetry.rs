// swarms/governance/src/telemetry.rs
//
// Layer 10: was `pub struct PolicyTelemetry;` with no methods
// (confirmed directly). Real: emits structured tracing for real
// GovernanceEvent occurrences.

use crate::events::GovernanceEvent;

pub struct PolicyTelemetry;

impl PolicyTelemetry {
    pub fn emit(tenant_id: &str, event: &GovernanceEvent) {
        tracing::info!(tenant_id, event = ?event, "governance event");
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn emit_does_not_panic_on_a_real_event() {
        PolicyTelemetry::emit("t1", &GovernanceEvent::BudgetExceeded);
    }
}
