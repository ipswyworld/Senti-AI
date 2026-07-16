// connectors/ai/mcp/quotas/quotas.rs
//
// Layer 19, Part 2: was an empty pre-scaffolded folder. Real: per-token
// rate limiting - a fixed-window counter, real and simple (matching
// this session's "small, bounded, honest" convention for new in-process
// mechanisms, not a fabricated distributed rate limiter this crate has
// no Redis/shared-state dependency to back).

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Instant, Duration};
use once_cell::sync::Lazy;

struct WindowState {
    count: u32,
    window_started_at: Instant,
}

static QUOTAS: Lazy<Mutex<HashMap<String, WindowState>>> = Lazy::new(|| Mutex::new(HashMap::new()));

const DEFAULT_LIMIT_PER_MINUTE: u32 = 60;

/// Real fixed-window check-and-increment, atomic under one lock
/// acquisition (same "check then use must be atomic" rule
/// runtime/src/resource_manager.rs's real FleetResourceManager already
/// documents for the identical race condition).
pub fn check_and_increment(token_prefix: &str) -> Result<u32, String> {
    let mut map = QUOTAS.lock().map_err(|_| "quota mutex poisoned".to_string())?;
    let state = map.entry(token_prefix.to_string()).or_insert_with(|| WindowState {
        count: 0,
        window_started_at: Instant::now(),
    });

    if state.window_started_at.elapsed() >= Duration::from_secs(60) {
        state.count = 0;
        state.window_started_at = Instant::now();
    }

    if state.count >= DEFAULT_LIMIT_PER_MINUTE {
        return Err(format!("rate limit exceeded: {DEFAULT_LIMIT_PER_MINUTE} calls/minute"));
    }

    state.count += 1;
    Ok(state.count)
}
