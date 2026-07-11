// swarms/team_swarm/src/metrics.rs
//
// Layer 10: was `pub struct SwarmMetrics;` with no methods (confirmed
// directly). Real: atomic counters over the real team-swarm lifecycle
// events.rs already models.

use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Default)]
pub struct SwarmMetrics {
    started:   AtomicU64,
    incidents: AtomicU64,
    recoveries: AtomicU64,
}

impl SwarmMetrics {
    pub fn new() -> Self { Self::default() }

    pub fn record_started(&self) { self.started.fetch_add(1, Ordering::Relaxed); }
    pub fn record_incident(&self) { self.incidents.fetch_add(1, Ordering::Relaxed); }
    pub fn record_recovery(&self) { self.recoveries.fetch_add(1, Ordering::Relaxed); }

    pub fn started(&self) -> u64 { self.started.load(Ordering::Relaxed) }
    pub fn incidents(&self) -> u64 { self.incidents.load(Ordering::Relaxed) }
    pub fn recoveries(&self) -> u64 { self.recoveries.load(Ordering::Relaxed) }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn counters_really_reflect_recorded_events() {
        let metrics = SwarmMetrics::new();
        metrics.record_incident();
        metrics.record_incident();
        metrics.record_recovery();
        assert_eq!(metrics.incidents(), 2);
        assert_eq!(metrics.recoveries(), 1);
    }
}
