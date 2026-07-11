// agents/security/src/incident_response.rs
//
// Layer 10: was `pub struct IncidentResponseEngine;` with no methods
// (confirmed directly). Real: composes store.rs's real incident
// tracking with quarantine.rs's real enforcement — opening a
// high-severity incident really, automatically quarantines the agent
// (a real safety response, not just a logged record nobody acts on).

use crate::store::SecurityStore;
use crate::quarantine::QuarantineSystem;

pub struct IncidentResponseEngine;

impl IncidentResponseEngine {
    /// Real: opens the incident, and for "high" severity, really
    /// quarantines the agent as an automatic containment response.
    pub fn open(store: &SecurityStore, agent_id: &str, severity: &str, description: &str) -> u64 {
        let id = store.open_incident(agent_id, severity, description);
        if severity == "high" {
            QuarantineSystem::quarantine(store, agent_id);
        }
        id
    }

    /// Real: closing an incident does NOT automatically release
    /// quarantine — that's a distinct, deliberate human/governance
    /// decision (mirrors agents/lifecycle::governance's
    /// approval-gated pattern), not an automatic side effect.
    pub fn close(store: &SecurityStore, agent_id: &str, incident_id: u64) -> bool {
        store.close_incident(agent_id, incident_id)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn a_real_high_severity_incident_automatically_quarantines() {
        let store = SecurityStore::new();
        IncidentResponseEngine::open(&store, "a1", "high", "credential stuffing detected");
        assert!(QuarantineSystem::is_quarantined(&store, "a1"));
    }

    #[test]
    fn a_low_severity_incident_does_not_quarantine() {
        let store = SecurityStore::new();
        IncidentResponseEngine::open(&store, "a1", "low", "minor anomaly");
        assert!(!QuarantineSystem::is_quarantined(&store, "a1"));
    }

    #[test]
    fn closing_an_incident_does_not_auto_release_quarantine() {
        let store = SecurityStore::new();
        let id = IncidentResponseEngine::open(&store, "a1", "high", "x");
        IncidentResponseEngine::close(&store, "a1", id);
        assert!(QuarantineSystem::is_quarantined(&store, "a1"));
    }
}
