// swarms/platform_swarm/src/metrics.rs
//
// Layer 10: was `pub struct PlatformSwarmMetrics;` with no methods
// (confirmed directly). Real: atomic counters over the real platform
// lifecycle events.rs already models.

use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Default)]
pub struct PlatformSwarmMetrics {
    starts:    AtomicU64,
    recoveries: AtomicU64,
    scaling_events: AtomicU64,
}

impl PlatformSwarmMetrics {
    pub fn new() -> Self { Self::default() }

    pub fn record_start(&self) { self.starts.fetch_add(1, Ordering::Relaxed); }
    pub fn record_recovery(&self) { self.recoveries.fetch_add(1, Ordering::Relaxed); }
    pub fn record_scaling_event(&self) { self.scaling_events.fetch_add(1, Ordering::Relaxed); }

    pub fn starts(&self) -> u64 { self.starts.load(Ordering::Relaxed) }
    pub fn recoveries(&self) -> u64 { self.recoveries.load(Ordering::Relaxed) }
    pub fn scaling_events(&self) -> u64 { self.scaling_events.load(Ordering::Relaxed) }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn counters_really_reflect_recorded_events() {
        let metrics = PlatformSwarmMetrics::new();
        metrics.record_start();
        metrics.record_recovery();
        metrics.record_recovery();
        assert_eq!(metrics.starts(), 1);
        assert_eq!(metrics.recoveries(), 2);
    }
}
