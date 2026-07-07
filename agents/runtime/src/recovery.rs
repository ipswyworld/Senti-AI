// agents/runtime/src/recovery.rs
// RecoveryManager handles failure mitigation actions

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RecoveryAction {
    Retry,
    Restart,
    Reassign,
    Rollback,
    Replay,
    Escalate,
    Abort,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FailureType {
    AgentFailure,
    WorkerFailure,
    ToolFailure,
    MemoryFailure,
    QueueFailure,
    CommunicationFailure,
    SwarmFailure,
    RuntimeFailure,
}

#[derive(Debug, Clone)]
pub struct RecoveryManager;

impl RecoveryManager {
    pub fn new() -> Self {
        Self
    }

    pub fn handle_failure(&self, failure: FailureType, retry_count: u32) -> RecoveryAction {
        match failure {
            FailureType::AgentFailure => {
                if retry_count < 3 {
                    RecoveryAction::Retry
                } else {
                    RecoveryAction::Reassign
                }
            }
            FailureType::WorkerFailure => RecoveryAction::Restart,
            FailureType::ToolFailure => RecoveryAction::Retry,
            FailureType::MemoryFailure => RecoveryAction::Rollback,
            FailureType::QueueFailure => RecoveryAction::Replay,
            FailureType::CommunicationFailure => {
                if retry_count < 2 {
                    RecoveryAction::Retry
                } else {
                    RecoveryAction::Escalate
                }
            }
            FailureType::SwarmFailure => RecoveryAction::Reassign,
            FailureType::RuntimeFailure => RecoveryAction::Abort,
        }
    }
}
