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
pub mod momo;
pub mod compliance;

// Track 2 Wave 1.6 — shared foundations named as prerequisites in
// workflows/CHARTER.md for the Automation & Workflow Engine, and reused
// by Planning/Sentinel/Digital Workers wherever they need a lifecycle
// state machine, multi-step transaction coordination, a durable command
// queue, or event routing.
pub mod state_machine;
pub mod transaction_manager;
pub mod command_processor;
pub mod event_processor;
// Track 2 Wave 3.20 — ranks/recommends over World Model + FEE results.
pub mod decision_engine;

pub use error::{CoreError, MemoryError, InferenceError, AuditError};
pub use types::Intent;
pub use fee;

