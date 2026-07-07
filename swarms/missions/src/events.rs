// swarms/missions/src/events.rs
// MissionEngineEvent enum definition matching specification

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MissionEngineEvent {
    MissionCreated { mission_id: String },
    MissionValidated { mission_id: String },
    MissionRejected { mission_id: String, reason: String },
    GoalDecomposed { mission_id: String },
    DependencyGraphCreated { mission_id: String },
    ExecutionPlanCreated { mission_id: String },
    OptimizationCompleted { mission_id: String },
    MissionApproved { mission_id: String },
    MissionScheduled { mission_id: String },
    MissionDispatched { mission_id: String },
    MissionCompleted { mission_id: String },
    MissionFailed { mission_id: String, error_msg: String },
    MissionReplayed { mission_id: String },
    MissionArchived { mission_id: String },
}
