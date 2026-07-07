use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Mutex;

#[derive(Debug, Clone, PartialEq)]
pub enum CircuitState {
    Closed,          // Normal operation
    Open,            // Failing — reject calls
    HalfOpen,        // Testing recovery
}

pub struct CircuitBreaker {
    name:            String,
    state:           Arc<Mutex<CircuitState>>,
    failure_count:   Arc<Mutex<u32>>,
    last_failure:    Arc<Mutex<Option<Instant>>>,
    failure_limit:   u32,
    reset_timeout:   Duration,
}

impl CircuitBreaker {
    pub fn new(name: &str, failure_limit: u32, reset_timeout: Duration) -> Self {
        Self {
            name:          name.to_string(),
            state:         Arc::new(Mutex::new(CircuitState::Closed)),
            failure_count: Arc::new(Mutex::new(0)),
            last_failure:  Arc::new(Mutex::new(None)),
            failure_limit,
            reset_timeout,
        }
    }

    pub fn llm_worker() -> Self {
        Self::new("llm_worker", 5, Duration::from_secs(30))
    }

    pub fn embedding_worker() -> Self {
        Self::new("embedding_worker", 3, Duration::from_secs(15))
    }

    pub fn rlm_worker() -> Self {
        Self::new("rlm_worker", 5, Duration::from_secs(30))
    }

    pub async fn is_open(&self) -> bool {
        let mut state = self.state.lock().await;

        if *state == CircuitState::Open {
            let last_fail = self.last_failure.lock().await;
            if let Some(t) = *last_fail {
                if t.elapsed() > self.reset_timeout {
                    *state = CircuitState::HalfOpen;
                    tracing::info!(
                        circuit = %self.name,
                        "Circuit breaker: HALF-OPEN (testing recovery)"
                    );
                    return false;
                }
            }
            return true;
        }

        false
    }

    pub async fn record_success(&self) {
        let mut state = self.state.lock().await;
        let mut count = self.failure_count.lock().await;
        *count = 0;
        *state = CircuitState::Closed;
    }

    pub async fn record_failure(&self) {
        let mut count = self.failure_count.lock().await;
        *count += 1;

        if *count >= self.failure_limit {
            let mut state = self.state.lock().await;
            let mut last  = self.last_failure.lock().await;
            *state = CircuitState::Open;
            *last  = Some(Instant::now());
            tracing::warn!(
                circuit = %self.name,
                failures = *count,
                "Circuit breaker OPEN"
            );
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}
