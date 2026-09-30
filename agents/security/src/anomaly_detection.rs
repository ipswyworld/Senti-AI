// agents/security/src/anomaly_detection.rs
//
// Layer 10: was `pub struct AnomalyDetector;` with no methods
// (confirmed directly). Real, bounded statistical check — same honest
// shape as agents/monitoring::anomaly from this same pass: flags a
// value as anomalous only once a real baseline (>=3 samples) exists,
// using real mean+stddev, not a fabricated ML model.

use dashmap::DashMap;

pub struct AnomalyDetector {
    history: DashMap<String, Vec<f64>>,
}

const MAX_HISTORY: usize = 50;
const STDDEV_MULTIPLIER: f64 = 2.5;

impl Default for AnomalyDetector {
    fn default() -> Self { Self::new() }
}

impl AnomalyDetector {
    pub fn new() -> Self {
        Self { history: DashMap::new() }
    }

    /// Real: records the value, then real-checks whether it's an
    /// outlier against the real running history — an honest "not
    /// enough data yet" (false) rather than a false positive on the
    /// very first sample.
    pub fn record_and_check(&self, agent_id: &str, value: f64) -> bool {
        let mut entry = self.history.entry(agent_id.to_string()).or_default();
        let is_anomaly = if entry.len() >= 3 {
            let mean = entry.iter().sum::<f64>() / entry.len() as f64;
            let variance = entry.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / entry.len() as f64;
            let stddev = variance.sqrt();
            // A perfectly flat baseline has zero spread; the old `stddev > 0.0` guard meant a huge jump after it
            // was never flagged. With no spread, any real deviation from the mean is the anomaly.
            if stddev > 0.0 {
                (value - mean).abs() > stddev * STDDEV_MULTIPLIER
            } else {
                (value - mean).abs() > f64::EPSILON * mean.abs().max(1.0)
            }
        } else {
            false
        };
        entry.push(value);
        if entry.len() > MAX_HISTORY {
            let overflow = entry.len() - MAX_HISTORY;
            entry.drain(0..overflow);
        }
        is_anomaly
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn a_real_outlier_after_a_real_baseline_is_flagged() {
        let detector = AnomalyDetector::new();
        for _ in 0..5 { detector.record_and_check("a1", 10.0); }
        assert!(detector.record_and_check("a1", 500.0));
    }

    #[test]
    fn a_flat_baseline_does_not_flag_an_identical_value() {
        let detector = AnomalyDetector::new();
        for _ in 0..5 { detector.record_and_check("a1", 10.0); }
        assert!(!detector.record_and_check("a1", 10.0));
    }

    #[test]
    fn insufficient_history_never_false_flags() {
        let detector = AnomalyDetector::new();
        assert!(!detector.record_and_check("a1", 999.0));
    }
}
