// swarms/platform_swarm/src/lib.rs
// Senti Platform Swarms Library

pub mod runtime;
pub mod coordinator;
pub mod lifecycle;
pub mod registry;
pub mod routing;
pub mod billing;
pub mod infrastructure;
pub mod monitoring;
pub mod orchestration;
pub mod security;
pub mod memory;
pub mod messaging;
pub mod synchronization;
pub mod governance;
pub mod metrics;
pub mod telemetry;
pub mod health;
pub mod config;
pub mod types;
pub mod events;
pub mod errors;
pub mod loader;

// Re-exports
pub use errors::PlatformSwarmError;
pub use events::PlatformSwarmEvent;
// Layer 10: PlatformSwarm (loader.rs's real boot-once resident swarm)
// was never re-exported at crate root before this pass — an oversight
// this fixes since registry.rs/runtime.rs now build directly on it.
pub use loader::PlatformSwarm;
pub use infrastructure::PlatformInfrastructureSwarm;
pub use routing::PlatformRoutingSwarm;
pub use memory::PlatformMemorySwarm;
pub use messaging::PlatformMessagingSwarm;
pub use monitoring::PlatformMonitoringSwarm;
pub use billing::PlatformBillingSwarm;
pub use security::PlatformSecuritySwarm;
pub use synchronization::PlatformSynchronizationSwarm;
pub use governance::PlatformGovernanceSwarm;
pub use runtime::PlatformSwarmRuntime;
pub use coordinator::PlatformSwarmCoordinator;
pub use lifecycle::{PlatformSwarmLifecycle, PlatformSwarmState};
pub use registry::PlatformSwarmRegistry;
pub use orchestration::PlatformSwarmOrchestrator;
pub use metrics::PlatformSwarmMetrics;
pub use telemetry::PlatformSwarmTelemetry;
pub use health::{PlatformSwarmHealth, PlatformHealth};
pub use config::PlatformSwarmConfig;
pub use types::PlatformSwarmType;
