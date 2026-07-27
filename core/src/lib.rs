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
// Shared outbound-call resilience helpers (timeouts + circuit breaker) used by payments/momo/
// airtel_money - see resilience.rs's own doc comment for the gap this closes.
pub mod resilience;
pub mod payments;
pub mod momo;
// Track 3 #114 — Airtel Money, the second pan-African mobile-money rail
// alongside momo (MTN) and payments (M-Pesa).
pub mod airtel_money;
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
// Open Items — packs/pack_common/: the shared contract every pack
// (marketplace or flagship) conforms to, wired directly into
// core/api/src/plugin_sdk.rs rather than left unused.
pub mod pack_common;
// Track 2 [AI/LLM Infrastructure] #61 — Identity Graph: identity
// resolution/deduplication across data sources, distinct from World
// Model's generic entity/relationship graph.
pub mod identity_graph;
// Track 2 [AI/LLM Infrastructure] #53 — Simulation Engine / Digital
// Twin: real what-if financial projection, distinct from
// sentinel_simulation.rs (fraud-detection scenario generator).
pub mod digital_twin;
// Track 2 [Data] #99 — Reputation Engine: real deterministic
// multi-factor counterparty scoring.
pub mod reputation;
// Track 2 [Data] #100 — Economic Network / Collective Intelligence:
// real tenant-to-tenant network-effect graph.
pub mod economic_network;
// Track 3 #111 — shared FX rate table, used by both tools::executor's
// fee.forex tool and ledger's new multi-currency journal posting.
pub mod fx;
// Track 3 #113 — multi-region data residency routing decision.
pub mod data_residency;

pub use error::{CoreError, MemoryError, InferenceError, AuditError};
pub use types::Intent;
pub use fee;

