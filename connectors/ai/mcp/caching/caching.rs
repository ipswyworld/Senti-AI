// connectors/ai/mcp/caching/caching.rs
//
// Layer 19, Part 2: was an empty pre-scaffolded folder. Real: short-TTL
// cache for repeat tool calls with identical arguments - most FEE
// formulas are pure functions of their input (deterministic: true on
// FormulaMetadata, a real field this session confirmed exists), so a
// repeat call with the same input is real, correct to serve from cache,
// not fabricated.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Instant, Duration};
use once_cell::sync::Lazy;
use serde_json::Value;

struct CacheEntry {
    value: Value,
    cached_at: Instant,
}

static CACHE: Lazy<Mutex<HashMap<String, CacheEntry>>> = Lazy::new(|| Mutex::new(HashMap::new()));
const TTL: Duration = Duration::from_secs(30);

fn cache_key(tool_name: &str, input: &Value) -> String {
    format!("{tool_name}:{}", input.to_string())
}

pub fn get(tool_name: &str, input: &Value) -> Option<Value> {
    let key = cache_key(tool_name, input);
    let mut cache = CACHE.lock().ok()?;
    match cache.get(&key) {
        Some(entry) if entry.cached_at.elapsed() < TTL => Some(entry.value.clone()),
        Some(_) => { cache.remove(&key); None }
        None => None,
    }
}

pub fn put(tool_name: &str, input: &Value, output: Value) {
    let key = cache_key(tool_name, input);
    if let Ok(mut cache) = CACHE.lock() {
        cache.insert(key, CacheEntry { value: output, cached_at: Instant::now() });
    }
}
