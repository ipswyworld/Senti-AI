// agents/registry/src/lib.rs
// Senti Agent Registry Library

pub mod registry;
pub mod discovery;
pub mod capabilities;
pub mod metadata;
pub mod routing;
pub mod heartbeat;
pub mod lifecycle;
pub mod health;
pub mod permissions;
pub mod metrics;
pub mod cache;
pub mod events;
pub mod config;
pub mod types;
pub mod errors;
pub mod storage;
pub mod versions;
pub mod status;
pub mod deployment;
pub mod matching;
pub mod indexing;
pub mod search;
pub mod validation;
pub mod governance;
pub mod telemetry;
pub mod definition;
pub mod definition_loader;
pub mod hydrator;
// Layer 11 (corrected): the real Agent Override Layer implementation —
// agents/OVERRIDE_LAYER_DESIGN.md was design-only before this.
pub mod override_def;
pub mod override_loader;
// Layer 10: real system-prompt resolution (file-or-synthesize), the
// other half of making the 404 real agents actually able to execute.
pub mod prompt_resolver;

// Re-exports
pub use registry::{AgentRegistry, Registration};
pub use discovery::Discovery;
pub use metadata::AgentMetadata;
pub use heartbeat::AgentHeartbeat;
pub use types::RegistryState;
pub use events::RegistryEvent;
pub use errors::RegistryError;
pub use capabilities::RegistryCapabilities;
pub use routing::RegistryRouter;
pub use lifecycle::RegistryLifecycle;
pub use health::RegistryHealthTracker;
pub use permissions::RegistryPermissions;
pub use metrics::RegistryMetrics;
pub use cache::RegistryCache;
pub use config::RegistryConfig;
pub use storage::RegistryStorage;
// Layer 10: the remaining real registry-support modules — capability
// indexing/search/matching/routing, version/status/deployment
// tracking, and registry-level validation/governance/telemetry — all
// were `pub struct X;` stubs with zero methods before this pass.
pub use matching::CapabilityMatcher;
pub use indexing::RegistryIndexer;
pub use search::RegistrySearchEngine;
pub use validation::{RegistryValidator, ValidationIssue};
pub use governance::RegistryGovernance;
pub use telemetry::RegistryTelemetry;
pub use deployment::{DeploymentTracker, DeploymentRecord};
pub use versions::VersionManager;
pub use status::{StatusManager, DefinitionStatus};
pub use override_def::{AgentOverride, TenantOverride, OverrideError};
pub use override_loader::{OverrideLoader, OverrideLoadError};
pub use prompt_resolver::PromptResolver;
