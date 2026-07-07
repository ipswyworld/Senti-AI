// swarms/team_swarm/src/errors.rs
// SwarmError enum definition

use thiserror::Error;

#[derive(Error, Debug, Clone, Copy, PartialEq, Eq)]
pub enum SwarmError {
    #[error("Swarm initialization failed")]
    Initialization,
    #[error("Agent assignment failed")]
    AssignmentFailed,
    #[error("Execution failed")]
    ExecutionError,
    #[error("Health check failed")]
    Unhealthy,
    #[error("Audit logging failed")]
    AuditFailed,
}
