// agents/runtime/src/manager.rs
// RuntimeManager handles overall runtime initialization, execution loop and states

use serde::{Serialize, Deserialize};
use std::sync::{Arc, Mutex};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum RuntimeManagerError {
    #[error("Invalid state transition from {from:?} to {to:?}")]
    InvalidTransition {
        from: RuntimeState,
        to: RuntimeState,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RuntimeState {
    Starting,
    Initializing,
    Ready,
    Running,
    Scaling,
    Maintenance,
    Recovering,
    Stopping,
    Stopped,
}

#[derive(Debug, Clone)]
pub struct RuntimeManager {
    current_state: Arc<Mutex<RuntimeState>>,
}

impl RuntimeManager {
    pub fn new() -> Self {
        Self {
            current_state: Arc::new(Mutex::new(RuntimeState::Stopped)),
        }
    }

    pub fn get_state(&self) -> RuntimeState {
        *self.current_state.lock().expect("RuntimeState mutex poisoned by a prior panicking holder")
    }

    pub fn transition_to(&self, next: RuntimeState) -> Result<(), RuntimeManagerError> {
        let mut state = self.current_state.lock().expect("RuntimeState mutex poisoned by a prior panicking holder");
        let current = *state;

        if !Self::is_valid_transition(current, next) {
            return Err(RuntimeManagerError::InvalidTransition { from: current, to: next });
        }

        *state = next;
        Ok(())
    }

    fn is_valid_transition(from: RuntimeState, to: RuntimeState) -> bool {
        if from == to {
            return true;
        }
        match from {
            RuntimeState::Stopped => to == RuntimeState::Starting,
            RuntimeState::Starting => to == RuntimeState::Initializing || to == RuntimeState::Stopped,
            RuntimeState::Initializing => to == RuntimeState::Ready || to == RuntimeState::Stopped,
            RuntimeState::Ready => {
                to == RuntimeState::Running || 
                to == RuntimeState::Maintenance || 
                to == RuntimeState::Stopping
            }
            RuntimeState::Running => {
                to == RuntimeState::Scaling || 
                to == RuntimeState::Recovering || 
                to == RuntimeState::Maintenance || 
                to == RuntimeState::Stopping
            }
            RuntimeState::Scaling => to == RuntimeState::Running || to == RuntimeState::Stopping,
            RuntimeState::Maintenance => to == RuntimeState::Ready || to == RuntimeState::Stopping,
            RuntimeState::Recovering => to == RuntimeState::Running || to == RuntimeState::Stopping,
            RuntimeState::Stopping => to == RuntimeState::Stopped,
        }
    }
}
