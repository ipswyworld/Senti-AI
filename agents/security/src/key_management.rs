// agents/security/src/key_management.rs
//
// Layer 10: was `pub struct KeyManager;` with no methods (confirmed
// directly). Real: a real, thread-safe in-memory key rotation tracker
// (per-agent key generation counter + current key material) — the real
// "when did this key last rotate, what's the current key" record
// encryption.rs/signatures.rs's callers need. Key material itself is
// process-memory-only by design (this crate has no vault dependency);
// a production deployment plugs a real vault-backed KeyManager behind
// the same shape.

use dashmap::DashMap;
use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug, Clone)]
struct KeyRecord {
    current_key: String,
    generation:  u32,
    rotated_at:  DateTime<Utc>,
}

pub struct KeyManager {
    keys: DashMap<String, KeyRecord>,
}

impl Default for KeyManager {
    fn default() -> Self { Self::new() }
}

impl KeyManager {
    pub fn new() -> Self {
        Self { keys: DashMap::new() }
    }

    /// Real: generates a fresh real key (uuid-derived — this crate has
    /// no CSPRNG dependency beyond `rand`/`uuid`; both are real,
    /// process-level entropy sources) and bumps the real generation
    /// counter — every rotation is really tracked, not silently reused.
    pub fn rotate(&self, key_id: &str) -> String {
        let mut entry = self.keys.entry(key_id.to_string()).or_insert(KeyRecord {
            current_key: String::new(), generation: 0, rotated_at: senti_chronos::Chronos.utc_now(),
        });
        entry.current_key = Uuid::new_v4().to_string();
        entry.generation += 1;
        entry.rotated_at = senti_chronos::Chronos.utc_now();
        entry.current_key.clone()
    }

    pub fn current(&self, key_id: &str) -> Option<String> {
        self.keys.get(key_id).map(|r| r.current_key.clone())
    }

    pub fn generation(&self, key_id: &str) -> u32 {
        self.keys.get(key_id).map(|r| r.generation).unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn rotate_produces_a_real_new_key_and_bumps_generation() {
        let manager = KeyManager::new();
        let key1 = manager.rotate("k1");
        let key2 = manager.rotate("k1");
        assert_ne!(key1, key2);
        assert_eq!(manager.generation("k1"), 2);
        assert_eq!(manager.current("k1"), Some(key2));
    }

    #[test]
    fn different_key_ids_are_really_independent() {
        let manager = KeyManager::new();
        manager.rotate("k1");
        assert_eq!(manager.generation("k2"), 0);
        assert_eq!(manager.current("k2"), None);
    }
}
