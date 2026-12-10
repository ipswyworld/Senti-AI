// swarms/control_plane/src/lib.rs
// Senti Swarm Control Library

pub mod audit;
pub mod config;
pub mod coordinator;
pub mod errors;
pub mod events;
pub mod governance;
pub mod lifecycle;
pub mod messaging;
pub mod metrics;
pub mod mission_dispatcher;
pub mod mission_planner;
pub mod priority;
pub mod recovery;
pub mod resource_allocator;
pub mod scheduler;
pub mod state;
pub mod supervisor;
pub mod swarm_builder;
pub mod swarm_control;
pub mod swarm_registry;
pub mod synchronization;
pub mod consensus;
pub mod telemetry;
pub mod types;
pub mod boot;
pub mod api;
pub mod routes_agents;

// Re-exports
pub use boot::SentiAgentSystem;
pub use routes_agents::agent_control_routes;
pub use swarm_control::{SwarmControl, SwarmController};
pub use mission_planner::MissionPlanner;
pub use mission_dispatcher::MissionDispatcher;
pub use swarm_builder::SwarmBuilder;
pub use resource_allocator::{ResourceAllocator, ScalingPolicy};
pub use swarm_registry::SwarmRegistry;
pub use supervisor::{SwarmSupervisor, Supervision};
pub use lifecycle::SwarmLifecycle;
pub use state::{SwarmState, SwarmSnapshot};
pub use governance::{SwarmPolicy, ApprovalState, MissionBudget};
pub use metrics::{CostReport, SwarmMetrics};
pub use audit::{AuditEntry, SwarmAuditTrail};
pub use events::SwarmControlEvent;
pub use types::{ScheduleType, Priority, SwarmType, CustomerSwarm, MissionState, SwarmState as SwarmExecutionState};
pub use errors::SwarmControlError;
pub use telemetry::SwarmTelemetry;
pub use config::SwarmConfig;
pub use coordinator::{SwarmCoordinator, CoordinatedTask, CoordinationError, CoordinationPlan, MAX_DELEGATION_DEPTH, MAX_MISSION_TASKS};
pub use mission_dispatcher::MissionDispatchState;
pub use priority::SwarmPriorityManager;
pub use scheduler::SwarmScheduler;
pub use recovery::SwarmRecoveryManager;
pub use messaging::SwarmMessagingManager;
pub use synchronization::SwarmSynchronizer;
pub use consensus::{LeaderElection, LeaderState, QuorumVoter, ProposalOutcome, SharedBlackboard, BlackboardEntry, DistributedLock, ConsensusError};
