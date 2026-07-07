// agents/security/src/errors.rs
// SecurityError enum definition

use thiserror::Error;

#[derive(Error, Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecurityError {
    #[error("Authentication failed")]
    AuthenticationFailed,
    #[error("Authorization denied")]
    AuthorizationDenied,
    #[error("Security violation detected")]
    SecurityViolation,
    #[error("Internal security failure")]
    Internal,
}
