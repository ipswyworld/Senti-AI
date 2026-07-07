// agents/lifecycle/src/events.rs
// LifecycleEvent enum definition matching specification

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LifecycleEvent {
    AgentCreated,
    AgentInitialized,
    AgentRegistered,
    AgentValidated,
    AgentActivated,
    AgentAssigned,
    MissionStarted,
    MissionCompleted,
    CheckpointCreated,
    HeartbeatPublished,
    AgentSuspended,
    AgentRecovered,
    UpgradeStarted,
    UpgradeCompleted,
    RollbackStarted,
    RollbackCompleted,
    AgentRetired,
    AgentArchived,
}
