// agents/security/src/lib.rs
// Senti Agent Security Library

pub mod engine;
pub mod authentication;
pub mod authorization;
pub mod identity;
pub mod certificates;
pub mod encryption;
pub mod signatures;
pub mod key_management;
pub mod secrets;
pub mod permissions;
pub mod policies;
pub mod sandbox;
pub mod isolation;
pub mod threat_detection;
pub mod anomaly_detection;
pub mod incident_response;
pub mod quarantine;
pub mod audit;
pub mod compliance;
pub mod telemetry;
pub mod metrics;
pub mod events;
pub mod config;
pub mod types;
pub mod errors;
// Layer 10: the real shared store every other module in this crate
// operates against (mirrors agents/lifecycle::store and
// agents/monitoring::store from this same pass).
pub mod store;

// Re-exports
pub use store::{SecurityStore, SecurityRecord, CertificateRecord, SecurityIncident};
pub use types::{TrustLevel, SecurityContext};
pub use errors::SecurityError;
pub use events::SecurityEvent;
pub use engine::SecurityEngine;
pub use authentication::AuthenticationEngine;
pub use authorization::AuthorizationEngine;
pub use identity::IdentityEngine;
pub use certificates::CertificateManager;
pub use encryption::EncryptionEngine;
pub use signatures::SignatureEngine;
pub use key_management::KeyManager;
pub use secrets::SecretManager;
pub use permissions::SecurityPermissions;
pub use policies::{SecurityPolicies, PolicyDecision};
pub use sandbox::{AgentSandbox, SandboxBudget};
pub use isolation::AgentIsolation;
pub use threat_detection::ThreatDetectionEngine;
pub use anomaly_detection::AnomalyDetector;
pub use incident_response::IncidentResponseEngine;
pub use quarantine::QuarantineSystem;
pub use audit::SecurityAudit;
pub use compliance::{ComplianceManager, ComplianceReport};
pub use telemetry::SecurityTelemetry;
pub use metrics::SecurityMetrics;
pub use config::SecurityConfig;
