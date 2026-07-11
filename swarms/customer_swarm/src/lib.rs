// swarms/customer_swarm/src/lib.rs
// Senti Customer Swarms Library

pub mod personal;
pub mod business;
pub mod institutional;
pub mod runtime;
pub mod coordinator;
pub mod lifecycle;
pub mod builder;
pub mod planner;
pub mod dispatcher;
pub mod registry;
pub mod assignments;
pub mod permissions;
pub mod memory;
pub mod monitoring;
pub mod telemetry;
pub mod governance;
pub mod metrics;
pub mod health;
pub mod config;
pub mod types;
pub mod events;
pub mod errors;

// Re-exports
pub use errors::CustomerSwarmError;
pub use events::CustomerSwarmEvent;
pub use builder::{CustomerSwarmBuilder, CustomerSwarmInstance};
pub use personal::PersonalSwarm;
pub use business::BusinessSwarm;
pub use institutional::InstitutionalSwarm;
pub use runtime::CustomerSwarmRuntime;
pub use coordinator::CustomerSwarmCoordinator;
pub use lifecycle::{CustomerSwarmLifecycle, SwarmLifecycleState};
pub use planner::CustomerSwarmPlanner;
pub use dispatcher::CustomerSwarmDispatcher;
pub use registry::CustomerSwarmRegistry;
pub use assignments::CustomerSwarmAssignments;
pub use permissions::CustomerSwarmPermissions;
pub use memory::CustomerSwarmMemory;
pub use monitoring::CustomerSwarmMonitoring;
pub use telemetry::CustomerSwarmTelemetry;
pub use governance::CustomerSwarmGovernance;
pub use metrics::CustomerSwarmMetrics;
pub use health::{CustomerSwarmHealth, SwarmHealth};
pub use config::CustomerSwarmConfig;
pub use types::CustomerSwarmType;
