// agents/lifecycle/src/errors.rs
// LifecycleError enum definition

use thiserror::Error;

#[derive(Error, Debug, Clone, Copy, PartialEq, Eq)]
pub enum LifecycleError {
    #[error("Invalid state transition")]
    InvalidTransition,
    #[error("Initialization failed")]
    InitializationFailed,
    #[error("Validation failed")]
    ValidationFailed,
    #[error("Registration failed")]
    RegistrationFailed,
    #[error("Internal lifecycle error")]
    Internal,
}
