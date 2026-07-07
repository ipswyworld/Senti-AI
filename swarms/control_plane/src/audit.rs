// swarms/control_plane/src/audit.rs
// AuditEntry and SwarmAuditTrail definitions

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEntry {
    pub event:     String,
    pub actor:     String,
    pub mission:   String,
    pub timestamp: String,
    pub outcome:   String,
}

pub struct SwarmAuditTrail;

impl SwarmAuditTrail {
    pub fn record(entry: AuditEntry) {
        tracing::info!(
            "AUDIT: event={} actor={} mission={} outcome={}",
            entry.event,
            entry.actor,
            entry.mission,
            entry.outcome
        );
    }
}
