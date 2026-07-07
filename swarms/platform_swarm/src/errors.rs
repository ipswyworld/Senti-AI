// swarms/platform_swarm/src/errors.rs
// PlatformSwarmError enum definition

use thiserror::Error;

#[derive(Error, Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlatformSwarmError {
    #[error("Platform swarm initialization failed")]
    Initialization,
    #[error("Routing failure")]
    RoutingFailed,
    #[error("Synchronization failure")]
    SyncFailed,
    #[error("Security violation")]
    SecurityViolation,
    #[error("Billing limit exceeded")]
    BillingLimit,
    #[error("Internal infrastructure failure")]
    InfrastructureError,
}
