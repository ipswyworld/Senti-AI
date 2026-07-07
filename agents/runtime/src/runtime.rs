// agents/runtime/src/runtime.rs
// AgentRuntime structure definition

use crate::types::RuntimeState;

pub struct AgentRuntime {
    pub runtime_id:       String,
    pub active_agents:    u32,
    pub running_missions: u32,
    pub state:            RuntimeState,
}

impl AgentRuntime {
    pub fn new(runtime_id: &str) -> Self {
        Self {
            runtime_id:       runtime_id.to_string(),
            active_agents:    0,
            running_missions: 0,
            state:            RuntimeState::Initializing,
        }
    }
}
