// swarms/missions/src/lib.rs
// Senti Mission Engine Library

pub mod engine;
pub mod intake;
pub mod validator;
pub mod planner;
pub mod decomposition;
pub mod dependency_graph;
pub mod execution_plan;
pub mod optimizer;
pub mod estimator;
pub mod priorities;
pub mod checkpoints;
pub mod replay;
pub mod lifecycle;
pub mod scheduler;
pub mod governance;
pub mod metrics;
pub mod telemetry;
pub mod events;
pub mod config;
pub mod types;
pub mod errors;

// Re-exports
pub use engine::MissionEngine;
pub use intake::MissionIntake;
pub use validator::MissionValidator;
pub use planner::MissionPlanner;
pub use decomposition::GoalDecomposer;
pub use dependency_graph::DependencyGraph;
pub use execution_plan::ExecutionPlan;
pub use optimizer::MissionOptimizer;
pub use estimator::ResourceEstimator;
pub use priorities::MissionPrioritizer;
pub use checkpoints::{CheckpointSystem, Checkpoint};
pub use replay::ReplayEngine;
pub use scheduler::MissionScheduler;
pub use governance::{MissionGovernance, GovernanceDecision};
pub use metrics::MissionMetrics;
pub use telemetry::MissionTelemetry;
pub use config::MissionConfig;
pub use events::MissionEngineEvent;
pub use types::{Mission, MissionPriority};
pub use errors::MissionEngineError;

// Re-export old lifecycle tracker if needed
pub use lifecycle::{MissionLifecycleTracker, MissionState};
