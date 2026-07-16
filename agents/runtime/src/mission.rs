// agents/runtime/src/mission.rs
// MissionExecutor coordinates mission execution and transition states

use serde::{Serialize, Deserialize};
use std::sync::{Arc, Mutex};
use thiserror::Error;
use senti_chronos::Chronos;

#[derive(Debug, Error)]
pub enum MissionExecutorError {
    #[error("Invalid state transition from {from:?} to {to:?}")]
    InvalidTransition {
        from: MissionState,
        to: MissionState,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MissionState {
    Created,
    Validated,
    Planned,
    Queued,
    Executing,
    Verifying,
    Completed,
    Archived,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MissionStateChange {
    pub from: MissionState,
    pub to: MissionState,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub reason: String,
}

#[derive(Debug, Clone)]
pub struct MissionExecutor {
    current_state: Arc<Mutex<MissionState>>,
    history: Arc<Mutex<Vec<MissionStateChange>>>,
}

impl MissionExecutor {
    pub fn new() -> Self {
        Self {
            current_state: Arc::new(Mutex::new(MissionState::Created)),
            history: Arc::new(Mutex::new(vec![MissionStateChange {
                from: MissionState::Created,
                to: MissionState::Created,
                timestamp: Chronos.utc_now(),
                reason: "Mission instantiation".to_string(),
            }])),
        }
    }

    pub fn get_state(&self) -> MissionState {
        *self.current_state.lock().expect("MissionState mutex poisoned by a prior panicking holder")
    }

    pub fn transition_to(&self, next: MissionState, reason: &str) -> Result<(), MissionExecutorError> {
        let mut state = self.current_state.lock().expect("MissionState mutex poisoned by a prior panicking holder");
        let current = *state;

        if !Self::is_valid_transition(current, next) {
            return Err(MissionExecutorError::InvalidTransition { from: current, to: next });
        }

        *state = next;
        self.history.lock().expect("MissionExecutor history mutex poisoned by a prior panicking holder").push(MissionStateChange {
            from: current,
            to: next,
            timestamp: Chronos.utc_now(),
            reason: reason.to_string(),
        });
        Ok(())
    }

    fn is_valid_transition(from: MissionState, to: MissionState) -> bool {
        if from == to {
            return true;
        }
        match from {
            MissionState::Created => to == MissionState::Validated,
            MissionState::Validated => to == MissionState::Planned,
            MissionState::Planned => to == MissionState::Queued,
            MissionState::Queued => to == MissionState::Executing,
            MissionState::Executing => to == MissionState::Verifying,
            MissionState::Verifying => to == MissionState::Completed,
            MissionState::Completed => to == MissionState::Archived,
            MissionState::Archived => false, // Terminal state
        }
    }
}
