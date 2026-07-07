// swarms/team_swarm/src/types.rs
// TeamSwarm structure definition

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeamSwarm {
    pub swarm_id:     String,
    pub name:         String,
    pub department:   String,
    pub active_agents: Vec<String>,
    pub healthy:      bool,
}
