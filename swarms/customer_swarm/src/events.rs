// swarms/customer_swarm/src/events.rs
// CustomerSwarmEvent enum definition matching specification

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CustomerSwarmEvent {
    CustomerSwarmCreated { swarm_id: String },
    CustomerAuthenticated { customer_id: String },
    MissionAccepted { mission_id: String },
    MissionRejected { mission_id: String, reason: String },
    PlanningStarted { mission_id: String },
    PlanningCompleted { mission_id: String },
    AgentsAssigned { swarm_id: String },
    ExecutionStarted { swarm_id: String },
    CheckpointCreated { swarm_id: String, checkpoint_id: String },
    MemoryPersisted { swarm_id: String },
    MissionCompleted { mission_id: String },
    MissionFailed { mission_id: String, error_msg: String },
    SwarmDestroyed { swarm_id: String },
}
