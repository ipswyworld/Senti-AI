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
