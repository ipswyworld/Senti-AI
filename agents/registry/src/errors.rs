// agents/registry/src/errors.rs
// RegistryError enum definition

use thiserror::Error;

#[derive(Error, Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegistryError {
    #[error("Registration failed")]
    RegistrationFailed,
    #[error("Agent not found")]
    NotFound,
    #[error("Invalid metadata")]
    InvalidMetadata,
    #[error("Internal registry error")]
    Internal,
}
