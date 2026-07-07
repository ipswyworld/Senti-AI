use thiserror::Error;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Error, Serialize, Deserialize)]
pub enum ComputeError {
    #[error("Division by zero: {0}")]
    DivisionByZero(String),

    #[error("Numeric overflow/underflow: {0}")]
    Overflow(String),

    #[error("Calculation precision error: {0}")]
    Precision(String),

    #[error("Required dependency formula '{0}' failed: {1}")]
    DependencyFailed(String, String),

    #[error("Internal calculation error: {0}")]
    Internal(String),
}
