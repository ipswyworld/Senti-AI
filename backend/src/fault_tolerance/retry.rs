use std::time::Duration;
use tokio::time::sleep;
use senti_core::error::InferenceError;

/// Retry an async operation with exponential backoff.
/// Only retries on transient errors (timeout, unavailable).
/// Never retries on validation failures or auth errors.
pub async fn with_backoff<T, F, Fut>(
    operation:   F,
    max_retries: u32,
    base_delay:  Duration,
) -> Result<T, InferenceError>
where
    F:   Fn() -> Fut,
    Fut: std::future::Future<Output = Result<T, InferenceError>>,
{
    let mut attempt = 0;

    loop {
        match operation().await {
            Ok(result) => return Ok(result),
            Err(e) => {
                attempt += 1;

                let is_retryable = matches!(&e,
                    InferenceError::Timeout { .. } |
                    InferenceError::WorkerUnavailable { .. }
                );

                if !is_retryable || attempt >= max_retries {
                    return Err(e);
                }

                let delay = base_delay * 2u32.pow(attempt - 1);
                let delay = delay.min(Duration::from_secs(10));

                tracing::warn!(
                    attempt,
                    max_retries,
                    delay_ms = delay.as_millis(),
                    "Retrying after error: {}", e
                );

                sleep(delay).await;
            }
        }
    }
}
