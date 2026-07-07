// swarms/governance/src/lib.rs
// Senti Swarm Governance Library

pub mod engine;
pub mod policy;
pub mod permissions;
pub mod approval;
pub mod budgets;
pub mod quotas;
pub mod tenancy;
pub mod isolation;
pub mod audit;
pub mod security;
pub mod enforcement;
pub mod validation;
pub mod lifecycle;
pub mod metrics;
pub mod telemetry;
pub mod events;
pub mod config;
pub mod types;
pub mod errors;
pub mod authentication;
pub mod authorization;
pub mod compliance;

// Re-exports
pub use engine::{GovernanceEngine, TenantScope};
pub use errors::GovernanceError;
pub use policy::Policy;
pub use permissions::Permission;
pub use approval::ApprovalState;
pub use budgets::BudgetEngine;
pub use quotas::QuotaEngine;
pub use tenancy::TenancyManager;
pub use isolation::IsolationManager;
pub use audit::AuditManager;
pub use security::SecurityEnforcer;
pub use enforcement::EnforcementEngine;
pub use validation::PolicyValidator;
pub use lifecycle::PolicyLifecycle;
pub use metrics::PolicyMetrics;
pub use telemetry::PolicyTelemetry;
pub use events::GovernanceEvent;
pub use config::PolicyConfig;
pub use types::PolicyType;
pub use authentication::PolicyAuthentication;
pub use authorization::PolicyAuthorization;
pub use compliance::PolicyCompliance;
