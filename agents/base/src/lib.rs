// agents/base/src/lib.rs
// Senti Universal Agent Template Base Library

pub mod agent;
pub mod audit;
pub mod base_agent;
pub mod capabilities;
pub mod communication;
pub mod config;
pub mod context;
pub mod errors;
pub mod events;
pub mod governance;
pub mod health;
pub mod identity;
pub mod lifecycle;
pub mod memory;
pub mod messaging;
pub mod metrics;
pub mod mission;
pub mod permissions;
pub mod profile;
pub mod registry;
pub mod runtime;
pub mod scheduler;
pub mod state;
pub mod swarm;
pub mod tools;
pub mod types;
pub mod workers;
pub mod templates;
// Layer 10: real agent execution — LlmPort/ToolPort injection points +
// the shared execution core every template calls.
pub mod execution;

// Re-exports
pub use agent::Agent;
pub use base_agent::BaseAgent;
pub use identity::AgentIdentity;
pub use profile::AgentProfile;
pub use config::AgentConfig;
pub use state::AgentState;
pub use permissions::AgentPermissions;
pub use capabilities::AgentCapabilities;
pub use context::{AgentContext, ContextWindow};
pub use health::{AgentHealth, HealthReport, HealthStatus};
pub use metrics::{AgentMetrics, RuntimeMetrics};
pub use types::{AgentCategory, AgentType};
pub use errors::AgentError;
pub use registry::RegistryIntegration;
pub use mission::{MissionAssignment, MissionExecution};
pub use swarm::{SwarmMembership, SwarmMember};
pub use runtime::{RuntimeAgent, RuntimeIntegration};
pub use scheduler::{ScheduleMode, SchedulerAccess};
pub use memory::{MemoryAccess, MemoryProvider, MemoryReference, MemoryContext};
pub use messaging::{Messaging, AgentMessage};
pub use tools::{ToolAccess, ToolManager, ToolRequest};
pub use workers::{WorkerAccess, WorkerManager, WorkerRequest};
pub use governance::Governed;
pub use communication::{Communication, CommunicationIntegration};
pub use audit::{AuditLogger, AuditEntry};
pub use events::AgentEvent;
pub use execution::{
    AgentTask, AgentOutput, ToolInvocationRecord, LlmPort, ToolPort, run_agent_turn, NoopLlm, NoopTools,
    Governance, RunLimits, GateDecision, ToolGate, AuditSink, AuditEvent, AuditKind, StopReason, PendingApproval,
    AllowAllGate, NullAudit, estimate_tokens, DEFAULT_MAX_STEPS, DEFAULT_MAX_TOKENS,
    MemoryStore, MemoryBinding, sanitize_memory_fact, MEMORY_FACT_MAX_CHARS, MEMORY_RECALL_LIMIT, MEMORY_WRITES_PER_RUN,
};
