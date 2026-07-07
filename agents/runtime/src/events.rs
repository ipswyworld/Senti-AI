// agents/runtime/src/events.rs
// RuntimeEvent enum definition matching specification

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RuntimeEvent {
    RuntimeStarted,
    RuntimeStopped,
    RuntimePaused,
    RuntimeRecovered,
    AgentStarted,
    AgentStopped,
    AgentRestarted,
    MissionStarted,
    MissionCompleted,
    CheckpointCreated,
    HeartbeatReceived,
    FailureDetected,
    RecoveryCompleted,
}
