// swarms/team_swarm/src/events.rs
// TeamSwarmEvent enum definition matching specification

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TeamSwarmEvent {
    SwarmStarted { swarm_id: String },
    SwarmStopped { swarm_id: String },
    AgentAdded { agent_id: String },
    AgentRemoved { agent_id: String },
    DepartmentUpdated { department: String },
    IncidentDetected { details: String },
    IncidentResolved { details: String },
    DeploymentStarted,
    DeploymentCompleted,
    HealthAlert { details: String },
    RecoveryStarted,
    RecoveryCompleted,
}
