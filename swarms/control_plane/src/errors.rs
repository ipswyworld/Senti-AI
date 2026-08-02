// swarms/control_plane/src/errors.rs
// SwarmControlError enum definition

use thiserror::Error;

#[derive(Error, Debug, Clone, Copy, PartialEq, Eq)]
pub enum SwarmControlError {
    #[error("Initialization failed")]
    Initialization,
    #[error("Mission validation failed")]
    Validation,
    #[error("Swarm build failed")]
    BuildFailed,
    #[error("Agent assignment failed")]
    AssignmentFailed,
    #[error("Resource allocation failed")]
    AllocationFailed,
    #[error("Supervision observe failed")]
    ObserveFailed,
    #[error("Supervision recover failed")]
    RecoverFailed,
    #[error("Swarm termination failed")]
    TerminationFailed,
    #[error("Internal orchestrator error")]
    Internal,
    #[error("Swarm not found in registry")]
    NotFound,
}
