//! runtime/src/lib.rs — senti-fleet-runtime
//!
//! SENTI_TODO.md Track 2 [Backend] #21 (Agent Runtime Platform), resolved
//! by runtime/CHARTER.md: the fleet/pool layer ABOVE agents/runtime's
//! single-agent execution engine. "The '10,000 Tax Agent instances,
//! borrow/reset/return' design: distinct from single-agent execution."
//!
//! Three pieces, per the CHARTER's own naming:
//!   - pool_manager: stateless pooled instances (borrow -> reset -> clear
//!     -> return), per agent_role, bounded capacity.
//!   - scheduler: fleet-level request routing - decides whether an
//!     incoming request gets an available pooled instance, spins up a
//!     new one, or backpressures - distinct from
//!     senti_agent_runtime::AgentScheduler, which schedules *tasks
//!     within* a single already-running agent.
//!   - resource_manager: real per-tenant concurrency quotas, distinct
//!     from agents/runtime::resources::ResourceManager, which is
//!     currently a two-line empty marker struct at the single-agent
//!     scope, left untouched here per the CHARTER's "don't duplicate"
//!     instruction (this crate's ResourceManager is the fleet-scope one
//!     the CHARTER actually asks for, not a copy of that stub).
//!
//! Honest scope, inherited from agents/runtime's own lib.rs doc-comment:
//! that crate documents itself as part of the dormant "System B" runtime
//! - core/api has zero Cargo dependency on it. This crate wraps it and
//! is equally real, tested, and equally not wired into a live HTTP path
//! today. Building it now (per explicit instruction to complete Layer 3)
//! means the fleet layer exists and is ready the moment System B's fate
//! is decided, rather than needing to be designed from scratch then.

pub mod pool_manager;
pub mod scheduler;
pub mod resource_manager;
pub mod invocation;

pub use pool_manager::{AgentPoolManager, PoolStats, PooledSlot, PoolError};
pub use scheduler::{FleetScheduler, DispatchDecision, DispatchRequest};
pub use resource_manager::{FleetResourceManager, TenantQuota, QuotaError};
pub use invocation::{StatelessInvocation, InvocationOutcome};
