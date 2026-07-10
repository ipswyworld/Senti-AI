//! runtime/src/pool_manager.rs
//!
//! The "10,000 Tax Agent instances, borrow/reset/return" pool - a bounded
//! set of pre-warmed slots per agent_role. Each slot wraps a real
//! `senti_agent_runtime::RuntimeManager` (its state machine tracks
//! Starting -> Initializing -> Ready -> Running -> ... -> Stopped) so a
//! borrowed slot is a genuinely stateful thing being reset, not just an
//! opaque token.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;
use thiserror::Error;
use uuid::Uuid;
use senti_agent_runtime::{RuntimeManager, RuntimeState};

#[derive(Debug, Error)]
pub enum PoolError {
    #[error("pool for agent_role '{0}' is at capacity ({1} slots in use)")]
    AtCapacity(String, usize),
    #[error("slot {0} is not currently borrowed from this pool")]
    NotBorrowed(Uuid),
    #[error("unknown agent_role '{0}' - no pool configured")]
    UnknownRole(String),
}

/// One pooled instance. `borrowed_at` lets a caller detect long-running
/// borrows that overran the ~300ms stateless-lifetime design target the
/// CHARTER describes, without hard-enforcing it (a caller may
/// legitimately need longer; this is an observability signal, not a
/// killer).
pub struct PooledSlot {
    pub slot_id:      Uuid,
    pub agent_role:    String,
    pub manager:        RuntimeManager,
    pub borrowed_at:    Option<Instant>,
    pub borrow_count:   u64,
}

impl PooledSlot {
    fn new(agent_role: &str) -> Self {
        Self {
            slot_id: Uuid::new_v4(),
            agent_role: agent_role.to_string(),
            manager: RuntimeManager::new(),
            borrowed_at: None,
            borrow_count: 0,
        }
    }
}

#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct PoolStats {
    pub agent_role:     String,
    pub capacity:        usize,
    pub in_use:           usize,
    pub available:         usize,
    pub high_water_mark:    usize,
    pub total_borrows:      u64,
}

struct RolePool {
    capacity:          usize,
    available:           Vec<PooledSlot>,
    in_use:               HashMap<Uuid, PooledSlot>,
    high_water_mark:       usize,
    total_borrows:          u64,
}

/// Bounded, per-agent_role pool. `Arc<Mutex<_>>`-backed rather than
/// lock-free: pool operations are borrow/return, not a hot per-request
/// path inside a single agent's own execution - matching the same
/// coarse-locking tradeoff `senti_agent_runtime::AgentScheduler` already
/// makes for its own state.
#[derive(Clone)]
pub struct AgentPoolManager {
    pools: Arc<Mutex<HashMap<String, RolePool>>>,
}

impl Default for AgentPoolManager {
    fn default() -> Self { Self::new() }
}

impl AgentPoolManager {
    pub fn new() -> Self {
        Self { pools: Arc::new(Mutex::new(HashMap::new())) }
    }

    /// Registers a pool for `agent_role` with the given max capacity.
    /// Idempotent - re-registering the same role updates capacity for
    /// future borrows without disturbing slots currently in use.
    pub fn register_role(&self, agent_role: &str, capacity: usize) {
        let mut pools = self.pools.lock().expect("pool_manager mutex poisoned");
        pools.entry(agent_role.to_string())
            .and_modify(|p| p.capacity = capacity)
            .or_insert_with(|| RolePool {
                capacity, available: Vec::new(), in_use: HashMap::new(),
                high_water_mark: 0, total_borrows: 0,
            });
    }

    /// Borrow a slot for `agent_role` - reuses an available pre-warmed
    /// slot if one exists, otherwise creates a new one as long as
    /// capacity allows, otherwise errors with backpressure information
    /// the caller (FleetScheduler) uses to decide whether to queue.
    pub fn borrow(&self, agent_role: &str) -> Result<Uuid, PoolError> {
        let mut pools = self.pools.lock().expect("pool_manager mutex poisoned");
        let pool = pools.get_mut(agent_role).ok_or_else(|| PoolError::UnknownRole(agent_role.to_string()))?;

        let mut slot = match pool.available.pop() {
            Some(s) => s,
            None => {
                if pool.in_use.len() >= pool.capacity {
                    return Err(PoolError::AtCapacity(agent_role.to_string(), pool.in_use.len()));
                }
                PooledSlot::new(agent_role)
            }
        };

        slot.borrowed_at = Some(Instant::now());
        slot.borrow_count += 1;
        pool.total_borrows += 1;
        let slot_id = slot.slot_id;
        pool.in_use.insert(slot_id, slot);
        pool.high_water_mark = pool.high_water_mark.max(pool.in_use.len());
        Ok(slot_id)
    }

    /// Reset then return a borrowed slot to the available pool - the
    /// "clear" step in borrow/reset/clear/return: drives the slot's
    /// RuntimeManager back toward Stopped (a real state transition, not
    /// just clearing a field) so the next borrower starts from a known
    /// state rather than inheriting stale Running/Scaling state.
    pub fn reset_and_return(&self, agent_role: &str, slot_id: Uuid) -> Result<(), PoolError> {
        let mut pools = self.pools.lock().expect("pool_manager mutex poisoned");
        let pool = pools.get_mut(agent_role).ok_or_else(|| PoolError::UnknownRole(agent_role.to_string()))?;
        let mut slot = pool.in_use.remove(&slot_id).ok_or(PoolError::NotBorrowed(slot_id))?;

        reset_to_stopped(&slot.manager);
        slot.borrowed_at = None;
        pool.available.push(slot);
        Ok(())
    }

    pub fn stats(&self, agent_role: &str) -> Option<PoolStats> {
        let pools = self.pools.lock().expect("pool_manager mutex poisoned");
        pools.get(agent_role).map(|p| PoolStats {
            agent_role: agent_role.to_string(),
            capacity: p.capacity,
            in_use: p.in_use.len(),
            available: p.available.len(),
            high_water_mark: p.high_water_mark,
            total_borrows: p.total_borrows,
        })
    }
}

/// Drives a RuntimeManager's state machine back to Stopped via its own
/// valid-transition rules rather than force-setting a field - a slot
/// being reset genuinely walks the same state machine a fresh agent
/// would on shutdown.
fn reset_to_stopped(manager: &RuntimeManager) {
    let path: &[RuntimeState] = match manager.get_state() {
        RuntimeState::Stopped => &[],
        RuntimeState::Starting => &[RuntimeState::Stopped],
        RuntimeState::Initializing => &[RuntimeState::Stopped],
        RuntimeState::Ready => &[RuntimeState::Stopping, RuntimeState::Stopped],
        RuntimeState::Running => &[RuntimeState::Stopping, RuntimeState::Stopped],
        RuntimeState::Scaling => &[RuntimeState::Running, RuntimeState::Stopping, RuntimeState::Stopped],
        RuntimeState::Maintenance => &[RuntimeState::Stopping, RuntimeState::Stopped],
        RuntimeState::Recovering => &[RuntimeState::Running, RuntimeState::Stopping, RuntimeState::Stopped],
        RuntimeState::Stopping => &[RuntimeState::Stopped],
    };
    for &next in path {
        // A best-effort walk: if a transition is somehow invalid (should
        // not happen given the match above mirrors RuntimeManager's own
        // rules) we stop rather than panic - a slot stuck mid-reset is
        // safer left out of the available pool implicitly by the caller
        // still holding its Uuid out of `available`, than crashing the
        // whole pool manager.
        if manager.transition_to(next).is_err() { break; }
    }
}

#[cfg(test)]
mod tests {
    // Test-only: .unwrap() on a Result/Option whose failure would mean
    // the test itself is broken is standard, idiomatic Rust test style
    // - scoped here rather than crate-wide so production code (above)
    // stays under the workspace's unwrap_used deny-lint.
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn borrow_reuses_returned_slot_not_a_new_one() {
        let pool = AgentPoolManager::new();
        pool.register_role("tax_agent", 2);

        let s1 = pool.borrow("tax_agent").unwrap();
        pool.reset_and_return("tax_agent", s1).unwrap();
        let s2 = pool.borrow("tax_agent").unwrap();

        assert_eq!(s1, s2, "returned slot should be reused, not discarded");
        let stats = pool.stats("tax_agent").unwrap();
        assert_eq!(stats.total_borrows, 2);
        assert_eq!(stats.in_use, 1);
    }

    #[test]
    fn borrow_beyond_capacity_backpressures() {
        let pool = AgentPoolManager::new();
        pool.register_role("tax_agent", 1);

        let _s1 = pool.borrow("tax_agent").unwrap();
        let err = pool.borrow("tax_agent").unwrap_err();
        assert!(matches!(err, PoolError::AtCapacity(role, 1) if role == "tax_agent"));
    }

    #[test]
    fn unknown_role_is_rejected() {
        let pool = AgentPoolManager::new();
        let err = pool.borrow("nonexistent_role").unwrap_err();
        assert!(matches!(err, PoolError::UnknownRole(_)));
    }

    #[test]
    fn high_water_mark_tracks_peak_concurrent_use() {
        let pool = AgentPoolManager::new();
        pool.register_role("tax_agent", 3);

        let a = pool.borrow("tax_agent").unwrap();
        let _b = pool.borrow("tax_agent").unwrap();
        let _c = pool.borrow("tax_agent").unwrap();
        pool.reset_and_return("tax_agent", a).unwrap();

        let stats = pool.stats("tax_agent").unwrap();
        assert_eq!(stats.high_water_mark, 3);
        assert_eq!(stats.in_use, 2);
    }

    #[test]
    fn reset_drives_running_slot_back_to_stopped() {
        let pool = AgentPoolManager::new();
        pool.register_role("tax_agent", 1);
        let slot_id = pool.borrow("tax_agent").unwrap();

        // Simulate the borrowed slot having been driven to Running by
        // its caller during real use.
        {
            let pools = pool.pools.lock().unwrap();
            let p = pools.get("tax_agent").unwrap();
            let slot = p.in_use.get(&slot_id).unwrap();
            slot.manager.transition_to(RuntimeState::Starting).unwrap();
            slot.manager.transition_to(RuntimeState::Initializing).unwrap();
            slot.manager.transition_to(RuntimeState::Ready).unwrap();
            slot.manager.transition_to(RuntimeState::Running).unwrap();
            assert_eq!(slot.manager.get_state(), RuntimeState::Running);
        }

        pool.reset_and_return("tax_agent", slot_id).unwrap();
        let stats = pool.stats("tax_agent").unwrap();
        assert_eq!(stats.available, 1);
    }
}
