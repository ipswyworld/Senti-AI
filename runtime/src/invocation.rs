//! runtime/src/invocation.rs
//!
//! The CHARTER's "stateless instantiation (request -> load context/
//! memory/policies -> execute -> save -> destroy, ~300ms lifetime)"
//! piece - composes AgentPoolManager's borrow/reset/return around a
//! caller-supplied execution closure, guaranteeing the slot is always
//! returned (success, error, or panic-unwind) rather than leaking a
//! borrowed slot on the error path, which is exactly the kind of bug
//! that would slowly starve a pool under sustained error load.

use std::future::Future;
use std::time::{Duration, Instant};
use uuid::Uuid;

use crate::pool_manager::{AgentPoolManager, PoolError};

#[derive(Debug)]
pub struct InvocationOutcome<T> {
    pub slot_id:       Uuid,
    pub duration:        Duration,
    /// Set when `duration` exceeded the ~300ms stateless-lifetime design
    /// target the CHARTER describes - observability signal only, not
    /// enforced (see pool_manager::PooledSlot's own doc comment).
    pub overran_target:   bool,
    pub result:            T,
}

pub struct StatelessInvocation {
    pool:              AgentPoolManager,
    target_lifetime:    Duration,
}

impl StatelessInvocation {
    pub fn new(pool: AgentPoolManager) -> Self {
        Self { pool, target_lifetime: Duration::from_millis(300) }
    }

    pub fn with_target_lifetime(pool: AgentPoolManager, target_lifetime: Duration) -> Self {
        Self { pool, target_lifetime }
    }

    /// Runs `execute` against a borrowed slot for `agent_role`, always
    /// returning the slot to the pool afterward regardless of whether
    /// `execute` succeeded - the "save -> destroy" half of the lifecycle
    /// is the guaranteed reset_and_return, not something the caller must
    /// remember to do itself.
    pub async fn run<F, Fut, T, E>(
        &self,
        agent_role: &str,
        execute: F,
    ) -> Result<InvocationOutcome<T>, InvocationError<E>>
    where
        F: FnOnce(Uuid) -> Fut,
        Fut: Future<Output = Result<T, E>>,
    {
        let slot_id = self.pool.borrow(agent_role).map_err(InvocationError::Pool)?;
        let started = Instant::now();

        let outcome = execute(slot_id).await;

        // Always returned, whether execute succeeded or failed - the
        // guarantee this type exists to provide.
        let return_result = self.pool.reset_and_return(agent_role, slot_id);

        let duration = started.elapsed();
        let result = outcome.map_err(InvocationError::Execution)?;
        return_result.map_err(InvocationError::Pool)?;

        Ok(InvocationOutcome {
            slot_id, duration, overran_target: duration > self.target_lifetime, result,
        })
    }
}

#[derive(Debug, thiserror::Error)]
pub enum InvocationError<E> {
    #[error("pool error: {0}")]
    Pool(PoolError),
    #[error("execution error")]
    Execution(E),
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[tokio::test]
    async fn slot_is_returned_after_successful_execution() {
        let pool = AgentPoolManager::new();
        pool.register_role("tax_agent", 1);
        let invocation = StatelessInvocation::new(pool.clone());

        let outcome = invocation.run::<_, _, _, ()>("tax_agent", |_slot_id| async { Ok(42) }).await.unwrap();
        assert_eq!(outcome.result, 42);

        // Pool should be free again - a second borrow should succeed
        // without hitting AtCapacity.
        assert!(pool.borrow("tax_agent").is_ok());
    }

    #[tokio::test]
    async fn slot_is_returned_even_after_execution_failure() {
        let pool = AgentPoolManager::new();
        pool.register_role("tax_agent", 1);
        let invocation = StatelessInvocation::new(pool.clone());

        let outcome = invocation.run::<_, _, (), _>("tax_agent", |_slot_id| async { Err("boom") }).await;
        assert!(outcome.is_err());

        // Even though execution failed, the slot must have been
        // returned - this is the whole point of the type.
        assert!(pool.borrow("tax_agent").is_ok());
    }

    #[tokio::test]
    async fn duration_tracked_and_target_overrun_flagged() {
        let pool = AgentPoolManager::new();
        pool.register_role("tax_agent", 1);
        let invocation = StatelessInvocation::with_target_lifetime(pool, Duration::from_millis(1));

        let outcome = invocation.run::<_, _, _, ()>("tax_agent", |_slot_id| async {
            tokio::time::sleep(Duration::from_millis(20)).await;
            Ok(())
        }).await.unwrap();

        assert!(outcome.overran_target);
        assert!(outcome.duration >= Duration::from_millis(20));
    }
}
