// swarms/team_swarm/src/lib.rs
// Senti Team Swarms Library

pub mod runtime;
pub mod registry;
pub mod coordinator;
pub mod executive;
pub mod engineering;
pub mod finance;
pub mod operations;
pub mod legal;
pub mod security;
pub mod research;
pub mod ai;
pub mod marketing;
pub mod support;
pub mod lifecycle;
pub mod health;
pub mod metrics;
pub mod events;
pub mod governance;
pub mod config;
pub mod types;
pub mod errors;
pub mod loader;

// Re-exports
pub use types::TeamSwarm;
// Layer 10: loader.rs's real boot-once resident swarm — re-exported
// under an alias since types::TeamSwarm already claims the plain name
// at crate root (a pre-existing naming collision between the two
// distinct TeamSwarm structs, confirmed directly; left as-is rather
// than renaming either and risking an existing call site).
pub use loader::TeamSwarm as ResidentTeamSwarm;
pub use errors::SwarmError;
pub use lifecycle::TeamSwarmLifecycle;
pub use events::TeamSwarmEvent;
pub use runtime::TeamSwarmRuntime;
pub use registry::TeamSwarmRegistry;
pub use coordinator::TeamSwarmCoordinator;
pub use health::SwarmHealthReport;
pub use metrics::SwarmMetrics;
pub use governance::SwarmGovernance;
pub use config::SwarmConfig;
pub use executive::ExecutiveSwarm;
pub use engineering::EngineeringSwarm;
pub use ai::AiSwarm;
pub use finance::FinanceSwarm;
pub use security::SecuritySwarm;
pub use operations::OperationsSwarm;
pub use legal::LegalSwarm;
pub use research::ResearchSwarm;
pub use marketing::MarketingSwarm;
pub use support::SupportSwarm;
