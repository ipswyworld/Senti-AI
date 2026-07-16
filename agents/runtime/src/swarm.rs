// agents/runtime/src/swarm.rs
// SwarmExecutor coordinates swarm lifecycle and execution states

use serde::{Serialize, Deserialize};
use std::sync::{Arc, Mutex};
use thiserror::Error;
use senti_chronos::Chronos;

#[derive(Debug, Error)]
pub enum SwarmExecutorError {
    #[error("Invalid state transition from {from:?} to {to:?}")]
    InvalidTransition {
        from: SwarmState,
        to: SwarmState,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SwarmState {
    Created,
    Building,
    Ready,
    Executing,
    Synchronizing,
    Completed,
    Destroyed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwarmStateChange {
    pub from: SwarmState,
    pub to: SwarmState,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub reason: String,
}

#[derive(Debug, Clone)]
pub struct SwarmExecutor {
    current_state: Arc<Mutex<SwarmState>>,
    history: Arc<Mutex<Vec<SwarmStateChange>>>,
}

impl SwarmExecutor {
    pub fn new() -> Self {
        Self {
            current_state: Arc::new(Mutex::new(SwarmState::Created)),
            history: Arc::new(Mutex::new(vec![SwarmStateChange {
                from: SwarmState::Created,
                to: SwarmState::Created,
                timestamp: Chronos.utc_now(),
                reason: "Swarm instantiation".to_string(),
            }])),
        }
    }

    pub fn get_state(&self) -> SwarmState {
        *self.current_state.lock().expect("SwarmState mutex poisoned by a prior panicking holder")
    }

    pub fn transition_to(&self, next: SwarmState, reason: &str) -> Result<(), SwarmExecutorError> {
        let mut state = self.current_state.lock().expect("SwarmState mutex poisoned by a prior panicking holder");
        let current = *state;

        if !Self::is_valid_transition(current, next) {
            return Err(SwarmExecutorError::InvalidTransition { from: current, to: next });
        }

        *state = next;
        self.history.lock().expect("SwarmExecutor history mutex poisoned by a prior panicking holder").push(SwarmStateChange {
            from: current,
            to: next,
            timestamp: Chronos.utc_now(),
            reason: reason.to_string(),
        });
        Ok(())
    }

    fn is_valid_transition(from: SwarmState, to: SwarmState) -> bool {
        if from == to {
            return true;
        }
        match from {
            SwarmState::Created => to == SwarmState::Building,
            SwarmState::Building => to == SwarmState::Ready,
            SwarmState::Ready => to == SwarmState::Executing,
            SwarmState::Executing => to == SwarmState::Synchronizing || to == SwarmState::Completed || to == SwarmState::Destroyed,
            SwarmState::Synchronizing => to == SwarmState::Executing || to == SwarmState::Completed || to == SwarmState::Destroyed,
            SwarmState::Completed => to == SwarmState::Destroyed,
            SwarmState::Destroyed => false, // Terminal state
        }
    }
}
