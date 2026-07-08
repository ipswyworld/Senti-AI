// KNOWN PRE-EXISTING DEBT — see platform/chronos/src/lib.rs's note. Tracked
// in SENTI_TODO.md as a follow-up, not fixed inline while wiring the lint.
#![allow(clippy::unwrap_used, clippy::panic)]

use std::collections::HashMap;
use std::sync::{Mutex, Arc};
use once_cell::sync::Lazy;
use senti_fee_engine::AnyFormula;

static REGISTRY: Lazy<Mutex<HashMap<String, Arc<dyn AnyFormula>>>> = Lazy::new(|| Mutex::new(HashMap::new()));

pub fn register(formula: Arc<dyn AnyFormula>) {
    let id = formula.metadata().id.to_string();
    if let Ok(mut registry) = REGISTRY.lock() {
        if registry.contains_key(&id) {
            panic!("Duplicate formula ID registration detected: {}", id);
        }
        registry.insert(id, formula);
    }
}

pub fn get(id: &str) -> Option<Arc<dyn AnyFormula>> {
    REGISTRY.lock().ok()?.get(id).cloned()
}

pub fn list_all() -> Vec<Arc<dyn AnyFormula>> {
    if let Ok(registry) = REGISTRY.lock() {
        registry.values().cloned().collect()
    } else {
        Vec::new()
    }
}
