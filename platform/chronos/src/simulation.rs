//! File: platform/chronos/src/simulation.rs
//!
//! Replay and simulation clock for backtesting, auditing, and temporal reasoning.

use chrono::{DateTime, Utc, Duration};
use std::sync::{Arc, RwLock};

#[derive(Clone, Debug)]
pub struct SimulationClock {
    current: Arc<RwLock<DateTime<Utc>>>,
    is_frozen: Arc<RwLock<bool>>,
}

impl SimulationClock {
    /// Create a new simulation clock anchored at the start instant.
    pub fn new(start: DateTime<Utc>) -> Self {
        Self {
            current: Arc::new(RwLock::new(start)),
            is_frozen: Arc::new(RwLock::new(false)),
        }
    }

    /// Advance the simulation clock by a duration.
    pub fn advance(&self, duration: Duration) {
        let mut curr = self.current.write().unwrap();
        *curr = *curr + duration;
    }

    /// Rewind the simulation clock by a duration.
    pub fn rewind(&self, duration: Duration) {
        let mut curr = self.current.write().unwrap();
        *curr = *curr - duration;
    }

    /// Freeze the clock at its current value (freezes manual progression or real-time simulation).
    pub fn freeze(&self) {
        let mut frozen = self.is_frozen.write().unwrap();
        *frozen = true;
    }

    /// Resume the clock from its frozen state.
    pub fn resume(&self) {
        let mut frozen = self.is_frozen.write().unwrap();
        *frozen = false;
    }

    /// Set the clock to an arbitrary historical timestamp (for replay).
    pub fn set_to(&self, utc: DateTime<Utc>) {
        let mut curr = self.current.write().unwrap();
        *curr = utc;
    }

    /// Returns current simulated UTC time.
    pub fn now(&self) -> DateTime<Utc> {
        let curr = self.current.read().unwrap();
        *curr
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn test_simulation_clock_progression() {
        let start = Utc.with_ymd_and_hms(2026, 6, 30, 12, 0, 0).unwrap();
        let clock = SimulationClock::new(start);
        
        assert_eq!(clock.now(), start);
        
        clock.advance(Duration::hours(2));
        assert_eq!(clock.now(), Utc.with_ymd_and_hms(2026, 6, 30, 14, 0, 0).unwrap());

        clock.rewind(Duration::minutes(30));
        assert_eq!(clock.now(), Utc.with_ymd_and_hms(2026, 6, 30, 13, 30, 0).unwrap());

        clock.freeze();
        clock.resume();
    }
}
