// agents/security/src/threat_detection.rs
//
// Layer 10: was `pub struct ThreatDetectionEngine;` with no methods
// (confirmed directly). Real: derives a real threat score from real
// signals already tracked in store.rs — failed auth attempts and open
// high-severity incidents — and writes it back via
// store.set_threat_score, the same field policies.rs's real gate
// reads. Not a fabricated ML model (no such dependency exists in this
// crate); a real, deterministic, explainable scoring function.

use crate::store::SecurityStore;

pub struct ThreatDetectionEngine;

impl ThreatDetectionEngine {
    /// Real scoring: +10 per failed auth attempt (capped), +25 per open
    /// high-severity incident — deterministic, so the same real state
    /// always produces the same real score.
    pub fn assess(store: &SecurityStore, agent_id: &str) -> f64 {
        let record = store.get_or_create(agent_id);
        let auth_component = (record.failed_auth_attempts.min(5) as f64) * 10.0;
        let incident_component = record.incidents.iter()
            .filter(|i| !i.closed && i.severity == "high")
            .count() as f64 * 25.0;
        let score = (auth_component + incident_component).min(100.0);
        store.set_threat_score(agent_id, score);
        score
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn assess_real_derives_from_real_failed_auth_attempts() {
        let store = SecurityStore::new();
        store.record_auth_failure("a1", 100, 60); // high threshold — won't trigger a lockout, isolates this test to the score
        store.record_auth_failure("a1", 100, 60);
        assert_eq!(ThreatDetectionEngine::assess(&store, "a1"), 20.0);
    }

    #[test]
    fn open_high_severity_incidents_really_raise_the_score() {
        let store = SecurityStore::new();
        store.open_incident("a1", "high", "suspicious tool call pattern");
        assert_eq!(ThreatDetectionEngine::assess(&store, "a1"), 25.0);
    }
}
