use std::sync::Mutex;
use std::collections::HashMap;
use once_cell::sync::Lazy;
use serde_json::Value;

static L1_CACHE: Lazy<Mutex<HashMap<String, Value>>> = Lazy::new(|| Mutex::new(HashMap::new()));

pub fn l1_get(key: &str) -> Option<Value> {
    L1_CACHE.lock().ok()?.get(key).cloned()
}

pub fn l1_set(key: &str, val: Value) {
    if let Ok(mut cache) = L1_CACHE.lock() {
        cache.insert(key.to_string(), val);
    }
}

static L2_CACHE: Lazy<Mutex<HashMap<String, Value>>> = Lazy::new(|| Mutex::new(HashMap::new()));

pub fn l2_get(key: &str) -> Option<Value> {
    L2_CACHE.lock().ok()?.get(key).cloned()
}

pub fn l2_set(key: &str, val: Value) {
    if let Ok(mut cache) = L2_CACHE.lock() {
        cache.insert(key.to_string(), val);
    }
}
