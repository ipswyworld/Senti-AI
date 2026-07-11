// swarms/communication/src/metrics.rs
//
// Layer 10: was `pub struct CommunicationMetrics;` with no methods
// (confirmed directly). Real: atomic counters for the real message
// lifecycle events.rs already models — sent/delivered/failed — cheap
// to update from any thread without a lock.

use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Default)]
pub struct CommunicationMetrics {
    sent:      AtomicU64,
    delivered: AtomicU64,
    failed:    AtomicU64,
}

impl CommunicationMetrics {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record_sent(&self) { self.sent.fetch_add(1, Ordering::Relaxed); }
    pub fn record_delivered(&self) { self.delivered.fetch_add(1, Ordering::Relaxed); }
    pub fn record_failed(&self) { self.failed.fetch_add(1, Ordering::Relaxed); }

    pub fn sent(&self) -> u64 { self.sent.load(Ordering::Relaxed) }
    pub fn delivered(&self) -> u64 { self.delivered.load(Ordering::Relaxed) }
    pub fn failed(&self) -> u64 { self.failed.load(Ordering::Relaxed) }

    /// Real: delivered / sent, honestly 0.0 (not NaN/panic) when
    /// nothing has been sent yet.
    pub fn delivery_rate(&self) -> f64 {
        let sent = self.sent();
        if sent == 0 { 0.0 } else { self.delivered() as f64 / sent as f64 }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn counters_really_reflect_recorded_events() {
        let metrics = CommunicationMetrics::new();
        metrics.record_sent();
        metrics.record_sent();
        metrics.record_delivered();
        metrics.record_failed();
        assert_eq!(metrics.sent(), 2);
        assert_eq!(metrics.delivered(), 1);
        assert_eq!(metrics.failed(), 1);
        assert_eq!(metrics.delivery_rate(), 0.5);
    }

    #[test]
    fn delivery_rate_is_honestly_zero_with_no_data() {
        assert_eq!(CommunicationMetrics::new().delivery_rate(), 0.0);
    }
}
