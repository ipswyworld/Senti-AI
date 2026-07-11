// swarms/missions/src/metrics.rs
//
// Layer 10: was `pub struct MissionMetrics;` with no methods
// (confirmed directly). Real: atomic counters over the real mission
// lifecycle events.rs already models.

use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Default)]
pub struct MissionMetrics {
    created:   AtomicU64,
    completed: AtomicU64,
    failed:    AtomicU64,
}

impl MissionMetrics {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record_created(&self) { self.created.fetch_add(1, Ordering::Relaxed); }
    pub fn record_completed(&self) { self.completed.fetch_add(1, Ordering::Relaxed); }
    pub fn record_failed(&self) { self.failed.fetch_add(1, Ordering::Relaxed); }

    pub fn created(&self) -> u64 { self.created.load(Ordering::Relaxed) }
    pub fn completed(&self) -> u64 { self.completed.load(Ordering::Relaxed) }
    pub fn failed(&self) -> u64 { self.failed.load(Ordering::Relaxed) }

    pub fn success_rate(&self) -> f64 {
        let total = self.completed() + self.failed();
        if total == 0 { 0.0 } else { self.completed() as f64 / total as f64 }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn counters_and_success_rate_really_reflect_recorded_events() {
        let metrics = MissionMetrics::new();
        metrics.record_created();
        metrics.record_completed();
        metrics.record_created();
        metrics.record_failed();
        assert_eq!(metrics.created(), 2);
        assert_eq!(metrics.success_rate(), 0.5);
    }
}
