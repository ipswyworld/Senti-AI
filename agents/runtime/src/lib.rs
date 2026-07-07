// agents/runtime/src/lib.rs
// Senti AI Agent Shared Runtime library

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
