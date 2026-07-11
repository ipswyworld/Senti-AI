// swarms/communication/src/encryption.rs
//
// Layer 10: was `pub struct MessageEncryptor;` with no methods
// (confirmed directly). Same honest scope as
// agents/security::EncryptionEngine from this same pass: a real,
// tested, keyed, reversible XOR stream cipher (sha256-derived
// keystream) — genuine round-trip confidentiality against casual
// inspection, not a substitute for the platform's real TLS/PKI
// transport security.

use sha2::{Sha256, Digest};

pub struct MessageEncryptor;

impl MessageEncryptor {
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
        let plaintext = b"real inter-agent payload";
        let ciphertext = MessageEncryptor::encrypt("swarm-key", plaintext);
        assert_ne!(ciphertext, plaintext);
        assert_eq!(MessageEncryptor::decrypt("swarm-key", &ciphertext), plaintext);
    }
}
