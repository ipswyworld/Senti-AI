// agents/runtime/src/memory.rs
// MemorySynchronizer handles context saving, loading, and caching

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use uuid::Uuid;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct MemoryContext {
    pub context_id: Uuid,
    pub variables:  HashMap<String, serde_json::Value>,
}

#[derive(Debug, Default)]
struct MemoryState {
    contexts: HashMap<Uuid, MemoryContext>,
    cache: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone)]
pub struct MemorySynchronizer {
    state: Arc<Mutex<MemoryState>>,
}

impl MemorySynchronizer {
    pub fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(MemoryState::default())),
        }
    }

    pub fn load_context(&self, context_id: Uuid) -> Option<MemoryContext> {
        let state = self.state.lock().expect("MemoryState mutex poisoned by a prior panicking holder");
        state.contexts.get(&context_id).cloned()
    }

    pub fn save_context(&self, context_id: Uuid, context: MemoryContext) {
        let mut state = self.state.lock().expect("MemoryState mutex poisoned by a prior panicking holder");
        state.contexts.insert(context_id, context);
    }

    pub fn update_cache(&self, key: &str, value: serde_json::Value) {
        let mut state = self.state.lock().expect("MemoryState mutex poisoned by a prior panicking holder");
        state.cache.insert(key.to_string(), value);
    }

    pub fn get_cached_value(&self, key: &str) -> Option<serde_json::Value> {
        let state = self.state.lock().expect("MemoryState mutex poisoned by a prior panicking holder");
        state.cache.get(key).cloned()
    }
}
