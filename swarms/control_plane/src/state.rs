// swarms/control_plane/src/state.rs
// SwarmState and SwarmSnapshot structure definitions

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwarmState {
    pub swarm_id:         String,
    pub mission_id:       String,
    pub active_agents:    Vec<String>,
    pub completed_agents: Vec<String>,
    pub failed_agents:    Vec<String>,
    pub status:           String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwarmSnapshot {
    pub timestamp:  String,
    pub checkpoint: u64,
    pub state:      SwarmState,
}
