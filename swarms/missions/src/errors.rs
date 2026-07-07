// swarms/missions/src/errors.rs
// MissionEngineError enum definition

use thiserror::Error;

#[derive(Error, Debug, Clone, Copy, PartialEq, Eq)]
pub enum MissionEngineError {
    #[error("Intake failed")]
    IntakeFailed,
    #[error("Validation failed")]
    ValidationFailed,
    #[error("Decomposition failed")]
    DecompositionFailed,
    #[error("Cycle detected in dependency graph")]
    CycleDetected,
    #[error("Planning failed")]
    PlanningFailed,
    #[error("Internal engine failure")]
    Internal,
}
