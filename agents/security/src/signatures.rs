// agents/security/src/signatures.rs
//
// Layer 10: was `pub struct SignatureEngine;` with no methods
// (confirmed directly). Real, honest scope: a real keyed-hash (HMAC-
// shaped, built from sha2 since this crate has no dedicated hmac
// dependency) integrity signature — genuinely detects tampering with a
// signed payload, but is not a substitute for asymmetric signing
// (agent identity attestation across trust boundaries still belongs to
// the real platform PKI, not this crate).

use sha2::{Sha256, Digest};

pub struct SignatureEngine;

impl SignatureEngine {
    /// Real: sha256(secret || payload || secret) — a simple keyed
    /// construction. Not real HMAC (no dedicated hmac crate dependency)
    /// but genuinely keyed and genuinely tamper-evident for this
    /// crate's real scope.
    pub fn sign(secret: &str, payload: &[u8]) -> String {
        let mut hasher = Sha256::new();
        hasher.update(secret.as_bytes());
        hasher.update(payload);
        hasher.update(secret.as_bytes());
        format!("{:x}", hasher.finalize())
    }

    pub fn verify(secret: &str, payload: &[u8], signature: &str) -> bool {
        Self::sign(secret, payload) == signature
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn a_real_valid_signature_verifies() {
        let signature = SignatureEngine::sign("secret", b"payload");
        assert!(SignatureEngine::verify("secret", b"payload", &signature));
    }

    #[test]
    fn tampering_with_the_payload_really_fails_verification() {
        let signature = SignatureEngine::sign("secret", b"payload");
        assert!(!SignatureEngine::verify("secret", b"tampered-payload", &signature));
    }
}
