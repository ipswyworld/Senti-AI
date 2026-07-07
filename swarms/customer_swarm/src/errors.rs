// swarms/customer_swarm/src/errors.rs
// CustomerSwarmError enum definition

use thiserror::Error;

#[derive(Error, Debug, Clone, Copy, PartialEq, Eq)]
pub enum CustomerSwarmError {
    #[error("Customer swarm initialization failed")]
    Initialization,
    #[error("Tenant isolation violation")]
    IsolationViolation,
    #[error("Authorization denied")]
    Unauthorized,
    #[error("Dynamic creation failed")]
    CreationFailed,
}
