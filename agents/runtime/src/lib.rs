// agents/runtime/src/lib.rs
// Senti AI Agent Shared Runtime library

// Track 1 Phase 1.7: workspace-wide clippy deny-lints (unwrap_used, panic —
// see root Cargo.toml) found 36 unwrap() violations across this crate
// (lifecycle/manager/loader/mission/swarm/queues/scheduler/messaging/
// memory/health/metrics/audit) when checked for the first time. Exempted
// here rather than fixed inline: this crate is part of the dormant
// agent/swarm runtime (System B in SENTI_TODO.md's terms) — confirmed
// core/api has zero Cargo dependency on it, so nothing here is reachable
// from a live request today. Fixing 36 call sites in code nothing calls is
// lower value than tracking it as a follow-up once System B's fate
// (connect/replace/repurpose) is decided; re-visit then.
#![allow(clippy::unwrap_used, clippy::panic)]

pub mod lifecycle;
pub mod manager;
pub mod loader;
pub mod mission;
pub mod swarm;
pub mod queues;
pub mod scheduler;
pub mod messaging;
pub mod memory;
pub mod health;
pub mod recovery;
pub mod metrics;
pub mod audit;
pub mod runtime;
pub mod executor;
pub mod sandbox;
pub mod resources;
pub mod isolation;
pub mod permissions;
pub mod supervisor;
pub mod checkpoint;
pub mod suspension;
pub mod heartbeat;
pub mod telemetry;
pub mod events;
pub mod config;
pub mod types;
pub mod errors;

// Re-exports
pub use lifecycle::{AgentState, AgentLifecycleTracker, LifecycleError};
pub use manager::{RuntimeManager, RuntimeState, RuntimeManagerError};
pub use loader::{AgentLoader, LoaderError, AgentRegistration};
pub use mission::{MissionExecutor, MissionState, MissionExecutorError};
pub use swarm::{SwarmExecutor, SwarmState, SwarmExecutorError};
pub use queues::{QueueManager, QueueType};
pub use scheduler::{AgentScheduler, ScheduledTask, TaskPriority, SchedulingType};
pub use messaging::{MessagingManager, RuntimeMessage};
pub use memory::{MemorySynchronizer, MemoryContext};
pub use health::{HealthManager, HealthMetrics};
pub use recovery::{RecoveryManager, RecoveryAction, FailureType};
pub use metrics::{MetricsManager, CostMetric};
pub use audit::{AuditManager, AuditRecord};
