#![allow(dead_code)]
#![allow(unused_imports)]

pub mod error;
pub mod ports;
pub mod self_model;
pub mod brain;

pub mod memory;
pub mod swarm;
pub mod capabilities;
pub mod tenants;
pub mod users;
pub mod policies;
pub mod learning;
pub mod types;
pub mod tools;
pub mod mcp_client;
pub mod ledger;
pub mod payments;
pub mod compliance;


pub use error::{CoreError, MemoryError, InferenceError, AuditError};
pub use types::Intent;
pub use fee;

