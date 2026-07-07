// swarms/missions/src/lifecycle.rs
// Mission lifecycle state machine tracker

use serde::{Serialize, Deserialize};
use thiserror::Error;
use senti_chronos::Chronos;

#[derive(Debug, Error)]
pub enum MissionError {
    #[error("Invalid state transition from {from:?} to {to:?}")]
    InvalidTransition {
        from: MissionState,
        to: MissionState,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MissionState {
    Created,
    Planning,
    Validation,
    SwarmSelection,
    AgentAssignment,
    Execution,
    Verification,
    MemoryUpdate,
    Audit,
    Closed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MissionStateChange {
    pub from: MissionState,
    pub to: MissionState,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub details: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MissionLifecycleTracker {
    pub current_state: MissionState,
    pub history: Vec<MissionStateChange>,
}

impl MissionLifecycleTracker {
    pub fn new() -> Self {
        Self {
            current_state: MissionState::Created,
            history: vec![MissionStateChange {
                from: MissionState::Created,
                to: MissionState::Created,
                timestamp: Chronos.utc_now(),
                details: "Mission initialization".to_string(),
            }],
        }
    }

    pub fn transition_to(&mut self, next: MissionState, details: &str) -> Result<(), MissionError> {
        let current = self.current_state;
        if !Self::is_valid_transition(current, next) {
            return Err(MissionError::InvalidTransition { from: current, to: next });
        }
        self.current_state = next;
        self.history.push(MissionStateChange {
            from: current,
            to: next,
            timestamp: Chronos.utc_now(),
            details: details.to_string(),
        });
        Ok(())
    }

    fn is_valid_transition(from: MissionState, to: MissionState) -> bool {
        if from == to {
            return true;
        }
        match from {
            MissionState::Created => to == MissionState::Planning || to == MissionState::Closed,
            MissionState::Planning => to == MissionState::Validation || to == MissionState::Closed,
            MissionState::Validation => to == MissionState::SwarmSelection || to == MissionState::Closed,
            MissionState::SwarmSelection => to == MissionState::AgentAssignment || to == MissionState::Closed,
            MissionState::AgentAssignment => to == MissionState::Execution || to == MissionState::Closed,
            MissionState::Execution => to == MissionState::Verification || to == MissionState::Closed,
            MissionState::Verification => to == MissionState::MemoryUpdate || to == MissionState::Closed,
            MissionState::MemoryUpdate => to == MissionState::Audit || to == MissionState::Closed,
            MissionState::Audit => to == MissionState::Closed,
            MissionState::Closed => false, // Terminal state
        }
    }
}
