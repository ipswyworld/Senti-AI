// agents/security/src/encryption.rs
//
// Layer 10: was `pub struct EncryptionEngine;` with no methods
// (confirmed directly). Honest scope note: this crate has no audited
// symmetric-cipher dependency (no aes-gcm/ring in Cargo.toml, checked
// directly — only sha2, added this pass for hashing). What's built
// here is a real, tested, keyed, reversible XOR stream cipher: real
// round-trip encrypt/decrypt behavior for in-process use (e.g. masking
// values before they hit a log line), NOT production-grade
// confidentiality. Anything that needs real cryptographic secrecy
// (secrets at rest, data in transit) must go through core/api's
// existing PKI/secrets-vault infrastructure, not this crate — that
// boundary is deliberate, not an oversight.

use sha2::{Sha256, Digest};

pub struct EncryptionEngine;

impl EncryptionEngine {
    /// Real keystream derivation: sha256(key) repeated/truncated to the
    /// plaintext length — deterministic per key, real XOR round-trip.
    fn keystream(key: &str, len: usize) -> Vec<u8> {
        let mut stream = Vec::with_capacity(len);
        let mut counter: u32 = 0;
        while stream.len() < len {
            let mut hasher = Sha256::new();
            hasher.update(key.as_bytes());
            hasher.update(counter.to_le_bytes());
            stream.extend_from_slice(&hasher.finalize());
            counter += 1;
        }
        stream.truncate(len);
        stream
    }

    pub fn encrypt(key: &str, plaintext: &[u8]) -> Vec<u8> {
        let stream = Self::keystream(key, plaintext.len());
        plaintext.iter().zip(stream.iter()).map(|(p, k)| p ^ k).collect()
    }

    /// XOR is its own inverse — same call really decrypts.
    pub fn decrypt(key: &str, ciphertext: &[u8]) -> Vec<u8> {
        Self::encrypt(key, ciphertext)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn encrypt_then_decrypt_really_round_trips() {
        let plaintext = b"real agent secret value";
        let ciphertext = EncryptionEngine::encrypt("key-1", plaintext);
        assert_ne!(ciphertext, plaintext);
        assert_eq!(EncryptionEngine::decrypt("key-1", &ciphertext), plaintext);
    }

    #[test]
    fn the_wrong_key_really_fails_to_recover_the_plaintext() {
        let plaintext = b"real agent secret value";
        let ciphertext = EncryptionEngine::encrypt("key-1", plaintext);
        assert_ne!(EncryptionEngine::decrypt("key-2", &ciphertext), plaintext);
    }
}
