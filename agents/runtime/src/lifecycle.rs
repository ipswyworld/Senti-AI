// agents/runtime/src/lifecycle.rs
// Agent lifecycle state machine implementation

use serde::{Serialize, Deserialize};
use thiserror::Error;
use senti_chronos::Chronos;

#[derive(Debug, Error)]
pub enum LifecycleError {
    #[error("Invalid state transition from {from:?} to {to:?}")]
    InvalidTransition {
        from: AgentState,
        to: AgentState,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AgentState {
    Created,
    Registered,
    Initializing,
    Ready,
    Idle,
    Assigned,
    Executing,
    Waiting,
    Completed,
    Archived,
    Retired,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StateChange {
    pub from: AgentState,
    pub to: AgentState,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentLifecycleTracker {
    pub current_state: AgentState,
    pub history: Vec<StateChange>,
}

impl AgentLifecycleTracker {
    pub fn new() -> Self {
        Self {
            current_state: AgentState::Created,
            history: vec![StateChange {
                from: AgentState::Created,
                to: AgentState::Created,
                timestamp: Chronos.utc_now(),
                reason: "Agent instantiation".to_string(),
            }],
        }
    }

    pub fn transition_to(&mut self, next: AgentState, reason: &str) -> Result<(), LifecycleError> {
        let current = self.current_state;
        if !Self::is_valid_transition(current, next) {
            return Err(LifecycleError::InvalidTransition { from: current, to: next });
        }
        self.current_state = next;
        self.history.push(StateChange {
            from: current,
            to: next,
            timestamp: Chronos.utc_now(),
            reason: reason.to_string(),
        });
        Ok(())
    }

    fn is_valid_transition(from: AgentState, to: AgentState) -> bool {
        if from == to {
            return true;
        }
        match from {
            AgentState::Created => to == AgentState::Registered || to == AgentState::Retired,
            AgentState::Registered => to == AgentState::Initializing || to == AgentState::Retired,
            AgentState::Initializing => to == AgentState::Ready || to == AgentState::Retired,
            AgentState::Ready => to == AgentState::Idle || to == AgentState::Assigned || to == AgentState::Retired,
            AgentState::Idle => to == AgentState::Assigned || to == AgentState::Retired,
            AgentState::Assigned => to == AgentState::Executing || to == AgentState::Retired,
            AgentState::Executing => to == AgentState::Waiting || to == AgentState::Completed || to == AgentState::Retired,
            AgentState::Waiting => to == AgentState::Executing || to == AgentState::Retired,
            AgentState::Completed => to == AgentState::Archived || to == AgentState::Retired,
            AgentState::Archived => to == AgentState::Retired,
            AgentState::Retired => false, // Terminal state
        }
    }
}
