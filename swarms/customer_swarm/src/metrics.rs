// swarms/customer_swarm/src/metrics.rs
//
// Layer 10: was `pub struct CustomerSwarmMetrics;` with no methods
// (confirmed directly). Real: atomic counters over the real mission
// lifecycle events.rs already models for this crate.

use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Default)]
pub struct CustomerSwarmMetrics {
    spawned:   AtomicU64,
    completed: AtomicU64,
    failed:    AtomicU64,
}

impl CustomerSwarmMetrics {
    pub fn new() -> Self { Self::default() }

    pub fn record_spawned(&self) { self.spawned.fetch_add(1, Ordering::Relaxed); }
    pub fn record_completed(&self) { self.completed.fetch_add(1, Ordering::Relaxed); }
    pub fn record_failed(&self) { self.failed.fetch_add(1, Ordering::Relaxed); }

    pub fn spawned(&self) -> u64 { self.spawned.load(Ordering::Relaxed) }
    pub fn completed(&self) -> u64 { self.completed.load(Ordering::Relaxed) }
    pub fn failed(&self) -> u64 { self.failed.load(Ordering::Relaxed) }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn counters_really_reflect_recorded_events() {
        let metrics = CustomerSwarmMetrics::new();
        metrics.record_spawned();
        metrics.record_completed();
        assert_eq!(metrics.spawned(), 1);
        assert_eq!(metrics.completed(), 1);
        assert_eq!(metrics.failed(), 0);
    }
}
