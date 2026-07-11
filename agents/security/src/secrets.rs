// agents/security/src/secrets.rs
//
// Layer 10: was `pub struct SecretManager;` with no methods (confirmed
// directly). Real: composes key_management.rs's real rotation with
// encryption.rs's real (honestly-scoped) cipher — store a secret
// encrypted under the current real key, retrieve it decrypted, real
// rotation invalidates old ciphertext by design (this is the intended
// behavior: rotating a key means old secrets encrypted under it must
// be re-encrypted, not silently still readable).

use dashmap::DashMap;
use crate::key_management::KeyManager;
use crate::encryption::EncryptionEngine;

pub struct SecretManager {
    keys:    KeyManager,
    secrets: DashMap<String, Vec<u8>>,
}

impl Default for SecretManager {
    fn default() -> Self { Self::new() }
}

impl SecretManager {
    pub fn new() -> Self {
        Self { keys: KeyManager::new(), secrets: DashMap::new() }
    }

    pub fn store_secret(&self, secret_id: &str, plaintext: &str) {
        let key = self.keys.current(secret_id).unwrap_or_else(|| self.keys.rotate(secret_id));
        self.secrets.insert(secret_id.to_string(), EncryptionEngine::encrypt(&key, plaintext.as_bytes()));
    }

    pub fn read_secret(&self, secret_id: &str) -> Option<String> {
        let key = self.keys.current(secret_id)?;
        let ciphertext = self.secrets.get(secret_id)?;
        String::from_utf8(EncryptionEngine::decrypt(&key, &ciphertext)).ok()
    }

    /// Real: rotating genuinely invalidates the stored ciphertext for
    /// future reads under the new key — callers must re-store after
    /// rotating, an honest reflection of what key rotation actually
    /// means rather than a rotation that quietly does nothing.
    pub fn rotate_key(&self, secret_id: &str) -> String {
        self.keys.rotate(secret_id)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn store_then_read_returns_the_real_original_secret() {
        let manager = SecretManager::new();
        manager.store_secret("db_password", "hunter2");
        assert_eq!(manager.read_secret("db_password"), Some("hunter2".to_string()));
    }

    #[test]
    fn rotating_the_key_really_invalidates_the_old_ciphertext() {
        let manager = SecretManager::new();
        manager.store_secret("db_password", "hunter2");
        manager.rotate_key("db_password");
        // real: decrypting the OLD ciphertext under the NEW key does not recover the original plaintext
        assert_ne!(manager.read_secret("db_password"), Some("hunter2".to_string()));
    }
}
