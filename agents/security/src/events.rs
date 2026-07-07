// agents/security/src/events.rs
// SecurityEvent enum definition matching specification

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SecurityEvent {
    AgentAuthenticated,
    AuthenticationFailed,
    AuthorizationGranted,
    AuthorizationDenied,
    ThreatDetected,
    ThreatResolved,
    SecurityViolation,
    AgentQuarantined,
    AgentRecovered,
    CertificateIssued,
    CertificateRevoked,
    SecretRotated,
    IncidentOpened,
    IncidentClosed,
}
