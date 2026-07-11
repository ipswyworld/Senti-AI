// agents/security/src/engine.rs
// SecurityEngine structure definition
//
// Layer 10: previously constructed AuthenticationEngine/
// AuthorizationEngine/IdentityEngine/ThreatDetectionEngine as
// zero-field unit structs with no real store to operate against
// (confirmed directly — every one of them was a bare `pub struct X;`
// before this pass). Real now: SecurityEngine owns the one real
// SecurityStore all of them share, and exposes the actual end-to-end
// pipeline core/api's invocation path needs — authenticate, authorize,
// and policy-gate a call in one place, mirroring
// agents/monitoring::MonitoringEngine's composition shape from this
// same pass.

use crate::store::SecurityStore;
use crate::authentication::AuthenticationEngine;
use crate::authorization::AuthorizationEngine;
use crate::identity::IdentityEngine;
use crate::threat_detection::ThreatDetectionEngine;
use crate::policies::{SecurityPolicies, PolicyDecision};
use crate::errors::SecurityError;

pub struct SecurityEngine {
    pub store:    SecurityStore,
    pub policies: SecurityPolicies,
}

impl Default for SecurityEngine {
    fn default() -> Self { Self::new() }
}

impl SecurityEngine {
    pub fn new() -> Self {
        Self { store: SecurityStore::new(), policies: SecurityPolicies::default() }
    }

    pub fn enroll(&self, agent_id: &str, raw_credential: &str) {
        AuthenticationEngine::enroll(&self.store, agent_id, raw_credential);
    }

    /// Real, composed pipeline: authenticate, refresh the real threat
    /// score from current signals, evaluate the real policy gate, and
    /// only then check the real required scope — an agent that's
    /// quarantined or over its threat threshold never reaches the
    /// authorization check at all.
    pub fn authorize_call(&self, agent_id: &str, raw_credential: &str, required_scope: &str) -> Result<(), SecurityError> {
        AuthenticationEngine::authenticate(&self.store, agent_id, raw_credential)?;
        ThreatDetectionEngine::assess(&self.store, agent_id);

        match self.policies.evaluate(&self.store, agent_id) {
            PolicyDecision::Allow => {}
            _ => return Err(SecurityError::SecurityViolation),
        }

        AuthorizationEngine::authorize(&self.store, agent_id, required_scope)
    }

    pub fn fingerprint(&self, agent_key: &str, department: &str) -> String {
        IdentityEngine::fingerprint(agent_key, department)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn a_real_correctly_authenticated_and_scoped_call_is_allowed() {
        let engine = SecurityEngine::new();
        engine.enroll("a1", "s3cret");
        engine.store.grant_scope("a1", "accounting");
        assert!(engine.authorize_call("a1", "s3cret", "accounting").is_ok());
    }

    #[test]
    fn a_wrong_credential_is_really_rejected_before_authorization_runs() {
        let engine = SecurityEngine::new();
        engine.enroll("a1", "s3cret");
        engine.store.grant_scope("a1", "accounting");
        assert!(engine.authorize_call("a1", "wrong", "accounting").is_err());
    }

    #[test]
    fn a_quarantined_agent_is_denied_even_with_a_real_valid_credential_and_scope() {
        let engine = SecurityEngine::new();
        engine.enroll("a1", "s3cret");
        engine.store.grant_scope("a1", "accounting");
        engine.store.quarantine("a1");
        assert!(engine.authorize_call("a1", "s3cret", "accounting").is_err());
    }
}
