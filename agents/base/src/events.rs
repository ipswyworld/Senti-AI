// agents/base/src/events.rs
// AgentEvent enum definition matching Part 3 specs exactly

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AgentEvent {
    AgentCreated,
    AgentRegistered,
    AgentStarted,
    HeartbeatReceived,
    MissionAccepted,
    MissionRejected,
    MissionStarted,
    MissionCompleted,
    MissionFailed,
    WorkerStarted,
    WorkerCompleted,
    ToolStarted,
    ToolCompleted,
    MemoryLoaded,
    MemorySaved,
    GovernanceValidated,
    AuditRecorded,
    AgentPaused,
    AgentResumed,
    AgentArchived,
    AgentRetired,
    AgentRecovered,
}
