// agents/security/src/engine.rs
// SecurityEngine structure definition

use crate::authentication::AuthenticationEngine;
use crate::authorization::AuthorizationEngine;
use crate::identity::IdentityEngine;
use crate::threat_detection::ThreatDetectionEngine;

pub struct SecurityEngine {
    pub authentication:     AuthenticationEngine,
    pub authorization:     AuthorizationEngine,
    pub identity:         IdentityEngine,
    pub threat_detection: ThreatDetectionEngine,
}

impl SecurityEngine {
    pub fn new() -> Self {
        Self {
            authentication:     AuthenticationEngine,
            authorization:     AuthorizationEngine,
            identity:         IdentityEngine,
            threat_detection: ThreatDetectionEngine,
        }
    }
}
