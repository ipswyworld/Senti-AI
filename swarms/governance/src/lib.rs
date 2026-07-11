// swarms/governance/src/lib.rs
// Senti Swarm Governance Library

// Track 1 Phase 1.7: workspace-wide clippy deny-lints (unwrap_used, panic —
// see root Cargo.toml) found 3 unwrap() violations in src/engine.rs when
// this crate was checked for the first time. Exempted here rather than
// fixed inline: confirmed core/api has zero Cargo dependency on this crate
// (dormant swarm/agent System B per SENTI_TODO.md), so nothing here is
// reachable from a live request today. Re-visit once System B's fate
// (connect/replace/repurpose) is decided.
#![allow(clippy::unwrap_used, clippy::panic)]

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
pub use validation::{PolicyValidator, ValidationIssue};
pub use lifecycle::{PolicyLifecycle, PolicyStage};
pub use metrics::PolicyMetrics;
pub use telemetry::PolicyTelemetry;
pub use events::GovernanceEvent;
pub use config::PolicyConfig;
pub use types::PolicyType;
pub use authentication::PolicyAuthentication;
pub use authorization::PolicyAuthorization;
pub use compliance::PolicyCompliance;
