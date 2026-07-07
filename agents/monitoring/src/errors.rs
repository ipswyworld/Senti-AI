// agents/monitoring/src/errors.rs
// MonitoringError enum definition

use thiserror::Error;

#[derive(Error, Debug, Clone, Copy, PartialEq, Eq)]
pub enum MonitoringError {
    #[error("Failed to collect metrics")]
    CollectionError,
    #[error("Telemetry dispatch failed")]
    TelemetryFailed,
    #[error("Internal monitoring failure")]
    Internal,
}
