// agents/lifecycle/src/lib.rs
// Senti Agent Lifecycle Library

pub mod lifecycle;
pub mod state_machine;
pub mod transitions;
pub mod initialization;
pub mod activation;
pub mod suspension;
pub mod recovery;
pub mod retirement;
pub mod upgrades;
pub mod rollback;
pub mod checkpoints;
pub mod heartbeat;
pub mod supervision;
pub mod validation;
pub mod governance;
pub mod metrics;
pub mod telemetry;
pub mod events;
pub mod config;
pub mod types;
pub mod errors;
// Layer 10: the real shared store every other module in this crate
// operates against (mirrors swarms/memory_sync's store.rs pattern).
pub mod store;

// Re-exports
pub use store::{LifecycleStore, LifecycleRecord};
pub use errors::LifecycleError;
pub use events::LifecycleEvent;
pub use types::AgentState;
pub use state_machine::LifecycleManager;
pub use lifecycle::LifecycleEngine;
pub use transitions::StateTransitions;
pub use initialization::AgentInitializer;
pub use activation::AgentActivator;
pub use suspension::AgentSuspender;
pub use recovery::AgentRecovery;
pub use retirement::AgentRetirement;
pub use upgrades::AgentUpgrader;
pub use rollback::AgentRollback;
pub use checkpoints::AgentCheckpoint;
pub use heartbeat::AgentHeartbeat;
pub use supervision::AgentSupervision;
pub use validation::AgentValidation;
pub use governance::AgentGovernance;
pub use metrics::AgentMetrics;
pub use telemetry::AgentTelemetry;
pub use config::AgentConfig;
