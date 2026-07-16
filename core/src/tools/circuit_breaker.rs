//! core/src/tools/circuit_breaker.rs
//!
//! Track 2 [Backend] #58: real backing for `platform.circuit_breaker`
//! (agents/platform/networking/{circuit_breaker,retry_coordinator}.toml).
//! Same three-state design (closed/open/half_open) as
//! brain/shujaa/ml_workers/model_backends/resilience.py's CircuitBreaker
//! (built earlier this session for #44) - a genuine Rust port of a
//! proven pattern, not a new invention, since Python and Rust callers
//! need the same semantics and neither can import the other's module.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use once_cell::sync::Lazy;
use serde::Serialize;
use serde_json::{json, Value};

use crate::error::CoreError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum BreakerState {
    Closed,
    Open,
    HalfOpen,
}

struct Breaker {
    state:               BreakerState,
    consecutive_failures: u32,
    failure_threshold:    u32,
    opened_at:             Option<Instant>,
    cooldown:              Duration,
}

impl Breaker {
    fn new(failure_threshold: u32, cooldown: Duration) -> Self {
        Self { state: BreakerState::Closed, consecutive_failures: 0, failure_threshold, opened_at: None, cooldown }
    }

    /// Real state evaluation - an Open breaker transitions itself to
    /// HalfOpen once the cooldown has genuinely elapsed (checked against
    /// a real Instant captured when it opened), not on a fixed timer
    /// tick a caller has to remember to run.
    fn current_state(&mut self) -> BreakerState {
        if self.state == BreakerState::Open {
            if let Some(opened_at) = self.opened_at {
                if opened_at.elapsed() >= self.cooldown {
                    self.state = BreakerState::HalfOpen;
                }
            }
        }
        self.state
    }

    fn record_success(&mut self) {
        self.consecutive_failures = 0;
        self.state = BreakerState::Closed;
        self.opened_at = None;
    }

    fn record_failure(&mut self) {
        self.consecutive_failures += 1;
        if self.state == BreakerState::HalfOpen || self.consecutive_failures >= self.failure_threshold {
            self.state = BreakerState::Open;
            self.opened_at = Some(Instant::now());
        }
    }
}

static BREAKERS: Lazy<Mutex<HashMap<String, Breaker>>> = Lazy::new(|| Mutex::new(HashMap::new()));

pub fn dispatch(params: &HashMap<String, Value>) -> Result<Value, CoreError> {
    let service = params.get("service").and_then(|v| v.as_str())
        .ok_or_else(|| CoreError::ValidationError { field: "service".into(), reason: "required string param".into() })?;
    let action = params.get("action").and_then(|v| v.as_str()).unwrap_or("check");
    let failure_threshold = params.get("failure_threshold").and_then(|v| v.as_u64()).unwrap_or(5) as u32;
    let cooldown_s = params.get("cooldown_s").and_then(|v| v.as_u64()).unwrap_or(30);

    let mut breakers = BREAKERS.lock().map_err(|_| CoreError::Internal("circuit breaker mutex poisoned".into()))?;
    let breaker = breakers.entry(service.to_string())
        .or_insert_with(|| Breaker::new(failure_threshold, Duration::from_secs(cooldown_s)));

    match action {
        "check" => {
            let state = breaker.current_state();
            Ok(json!({ "service": service, "state": state, "allow_call": state != BreakerState::Open, "consecutive_failures": breaker.consecutive_failures }))
        }
        "record_success" => {
            breaker.record_success();
            Ok(json!({ "service": service, "state": breaker.state, "consecutive_failures": 0 }))
        }
        "record_failure" => {
            breaker.record_failure();
            let state = breaker.current_state();
            Ok(json!({ "service": service, "state": state, "consecutive_failures": breaker.consecutive_failures }))
        }
        other => Err(CoreError::ValidationError { field: "action".into(), reason: format!("unknown action '{}', expected check|record_success|record_failure", other) }),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    use super::*;

    fn params(service: &str, action: &str) -> HashMap<String, Value> {
        let mut p = HashMap::new();
        p.insert("service".to_string(), json!(service));
        p.insert("action".to_string(), json!(action));
        p.insert("failure_threshold".to_string(), json!(2));
        p.insert("cooldown_s".to_string(), json!(1));
        p
    }

    #[test]
    fn opens_after_threshold_consecutive_failures() {
        let svc = format!("test_svc_{}", uuid::Uuid::new_v4());
        dispatch(&params(&svc, "record_failure")).unwrap();
        let r = dispatch(&params(&svc, "record_failure")).unwrap();
        assert_eq!(r["state"], json!("Open"));
        assert_eq!(r["consecutive_failures"], json!(2));
    }

    #[test]
    fn success_resets_to_closed() {
        let svc = format!("test_svc_{}", uuid::Uuid::new_v4());
        dispatch(&params(&svc, "record_failure")).unwrap();
        dispatch(&params(&svc, "record_failure")).unwrap();
        let r = dispatch(&params(&svc, "record_success")).unwrap();
        assert_eq!(r["state"], json!("Closed"));
    }

    #[test]
    fn open_blocks_calls_via_check() {
        let svc = format!("test_svc_{}", uuid::Uuid::new_v4());
        dispatch(&params(&svc, "record_failure")).unwrap();
        dispatch(&params(&svc, "record_failure")).unwrap();
        let r = dispatch(&params(&svc, "check")).unwrap();
        assert_eq!(r["allow_call"], json!(false));
    }
}
