// swarms/control_plane/src/events.rs
// SwarmControlEvent enum definition mapping all specified required events

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SwarmControlEvent {
    // Mission events
    MissionCreated { mission_id: String },
    MissionQueued { mission_id: String },
    MissionValidated { mission_id: String },
    MissionRejected { mission_id: String, reason: String },
    MissionStarted { mission_id: String },
    MissionPaused { mission_id: String },
    MissionResumed { mission_id: String },
    MissionCompleted { mission_id: String },
    MissionCancelled { mission_id: String },

    // Swarm events
    SwarmCreated { swarm_id: String },
    SwarmRegistered { swarm_id: String },
    SwarmReady { swarm_id: String },
    SwarmStarted { swarm_id: String },
    SwarmExecuting { swarm_id: String },
    SwarmCompleted { swarm_id: String },
    SwarmArchived { swarm_id: String },
    SwarmDestroyed { swarm_id: String },

    // Agent events
    AgentAssigned { swarm_id: String, agent_id: String },
    AgentRemoved { swarm_id: String, agent_id: String },
    AgentsAssigned { swarm_id: String },

    // Resource events
    ResourceAllocated { swarm_id: String, resource_type: String },
    ResourceReleased { swarm_id: String, resource_type: String },
    ResourcesAllocated { swarm_id: String },

    // Recovery & Checkpoint events
    RecoveryStarted { swarm_id: String },
    RecoveryCompleted { swarm_id: String },
    CheckpointCreated { swarm_id: String, checkpoint_id: u64 },
    CheckpointRecovered { swarm_id: String, checkpoint_id: u64 },

    // Scaling events
    ScalingStarted { swarm_id: String },
    ScalingCompleted { swarm_id: String },

    // Sync events
    SynchronizationStarted { swarm_id: String },
    SynchronizationCompleted { swarm_id: String },

    // Planning events
    PlanningCompleted { swarm_id: String },
    ExecutionStarted { swarm_id: String },
}
