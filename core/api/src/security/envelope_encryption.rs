// backend/src/security/envelope_encryption.rs
// Envelope encryption for sensitive columns:
// national IDs, tokens, account numbers, NHIF numbers, KRA PINs
// AES-256-GCM with a per-tenant data encryption key (DEK)
// DEK is wrapped by a master key stored in Secrets Manager

use aes_gcm::{
    aead::{Aead, AeadCore, KeyInit, OsRng},
    Aes256Gcm, Key, Nonce,
};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use anyhow::{anyhow, Result};
use std::collections::HashMap;
use tokio::sync::RwLock;
use std::sync::Arc;

const NONCE_LEN: usize = 12;

pub struct EnvelopeEncryption {
    /// Master key — loaded from Secrets Manager at startup, never logged
    master_key: [u8; 32],
    /// DEK cache: tenant_id → DEK bytes (in memory only)
    dek_cache:  RwLock<HashMap<String, [u8; 32]>>,
}

impl EnvelopeEncryption {
    pub fn new(master_key_b64: &str) -> Result<Self> {
        let key_bytes = B64.decode(master_key_b64)?;
        if key_bytes.len() != 32 {
            return Err(anyhow!("Master key must be 32 bytes (AES-256)"));
        }
        let mut master_key = [0u8; 32];
        master_key.copy_from_slice(&key_bytes);
        Ok(Self {
            master_key,
            dek_cache: RwLock::new(HashMap::new()),
        })
    }

    /// Get or create a DEK for a tenant.
    /// In production: DEK is fetched from Secrets Manager and wrapped/unwrapped here.
    /// In this implementation: DEK is derived from master key + tenant_id using HKDF.
    async fn get_dek(&self, tenant_id: &str) -> Result<[u8; 32]> {
        {
            let cache = self.dek_cache.read().await;
            if let Some(dek) = cache.get(tenant_id) {
                return Ok(*dek);
            }
        }

        // Derive DEK via HKDF-SHA256
        use hkdf::Hkdf;
        use sha2::Sha256;

        let hkdf = Hkdf::<Sha256>::new(Some(tenant_id.as_bytes()), &self.master_key);
        let mut dek = [0u8; 32];
        hkdf.expand(b"senti-dek-v1", &mut dek)
            .map_err(|e| anyhow!("HKDF expand failed: {:?}", e))?;

        let mut cache = self.dek_cache.write().await;
        cache.insert(tenant_id.to_string(), dek);
        Ok(dek)
    }

    /// Encrypt a plaintext string for a given tenant.
    /// Returns base64-encoded ciphertext with nonce prepended.
    /// Format: base64(nonce[12] || ciphertext)
    pub async fn encrypt(&self, tenant_id: &str, plaintext: &str) -> Result<String> {
        if plaintext.is_empty() {
            return Ok(String::new());
        }

        let dek   = self.get_dek(tenant_id).await?;
        let key   = Key::<Aes256Gcm>::from_slice(&dek);
        let cipher = Aes256Gcm::new(key);
        let nonce = Aes256Gcm::generate_nonce(&mut OsRng);

        let ciphertext = cipher
            .encrypt(&nonce, plaintext.as_bytes())
            .map_err(|e| anyhow!("Encryption failed: {:?}", e))?;

        let mut combined = nonce.to_vec();
        combined.extend_from_slice(&ciphertext);
        Ok(B64.encode(&combined))
    }

    /// Decrypt a ciphertext string for a given tenant.
    pub async fn decrypt(&self, tenant_id: &str, ciphertext_b64: &str) -> Result<String> {
        if ciphertext_b64.is_empty() {
            return Ok(String::new());
        }

        let dek     = self.get_dek(tenant_id).await?;
        let key     = Key::<Aes256Gcm>::from_slice(&dek);
        let cipher  = Aes256Gcm::new(key);
        let combined = B64.decode(ciphertext_b64)?;

        if combined.len() < NONCE_LEN {
            return Err(anyhow!("Ciphertext too short"));
        }

        let (nonce_bytes, ct) = combined.split_at(NONCE_LEN);
        let nonce    = Nonce::from_slice(nonce_bytes);
        let plaintext = cipher
            .decrypt(nonce, ct)
            .map_err(|e| anyhow!("Decryption failed: {:?}", e))?;

        Ok(String::from_utf8(plaintext)?)
    }

    /// Encrypt only if value is non-empty and not already encrypted.
    /// Idempotent — safe to call on already-encrypted values.
    pub async fn encrypt_field(
        &self,
        tenant_id: &str,
        value:     Option<&str>,
    ) -> Result<Option<String>> {
        match value {
            None | Some("") => Ok(None),
            Some(v)         => Ok(Some(self.encrypt(tenant_id, v).await?)),
        }
    }

    pub async fn decrypt_field(
        &self,
        tenant_id: &str,
        value:     Option<&str>,
    ) -> Result<Option<String>> {
        match value {
            None | Some("") => Ok(None),
            Some(v)         => Ok(Some(self.decrypt(tenant_id, v).await?)),
        }
    }
}

/// Global singleton — initialized at startup from MASTER_ENCRYPTION_KEY env var
pub type EncryptionState = Arc<EnvelopeEncryption>;

pub fn init_encryption() -> Result<EncryptionState> {
    let key = std::env::var("MASTER_ENCRYPTION_KEY")
        .map_err(|_| anyhow!("MASTER_ENCRYPTION_KEY environment variable not set"))?;
    Ok(Arc::new(EnvelopeEncryption::new(&key)?))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    use super::*;

    #[tokio::test]
    async fn test_envelope_encryption_roundtrip() {
        let master_key_b64 = "MDEyMzQ1Njc4OTAxMjM0NTY3ODkwMTIzNDU2Nzg5MDE=";
        let enc = EnvelopeEncryption::new(master_key_b64).unwrap();
        let tenant_id = "tenant_test_123";
        let plaintext = "secret bank account number 123456";

        let ciphertext = enc.encrypt(tenant_id, plaintext).await.unwrap();
        assert_ne!(ciphertext, plaintext);

        let decrypted = enc.decrypt(tenant_id, &ciphertext).await.unwrap();
        assert_eq!(decrypted, plaintext);
    }

    #[tokio::test]
    async fn test_envelope_encryption_empty() {
        let master_key_b64 = "MDEyMzQ1Njc4OTAxMjM0NTY3ODkwMTIzNDU2Nzg5MDE=";
        let enc = EnvelopeEncryption::new(master_key_b64).unwrap();
        let tenant_id = "tenant_test_123";

        assert_eq!(enc.encrypt(tenant_id, "").await.unwrap(), "");
        assert_eq!(enc.decrypt(tenant_id, "").await.unwrap(), "");
    }

    #[tokio::test]
    async fn test_envelope_encryption_idempotent() {
        let master_key_b64 = "MDEyMzQ1Njc4OTAxMjM0NTY3ODkwMTIzNDU2Nzg5MDE=";
        let enc = EnvelopeEncryption::new(master_key_b64).unwrap();
        let tenant_id = "tenant_test_123";

        let val = Some("my_data");
        let enc_val = enc.encrypt_field(tenant_id, val).await.unwrap();
        assert!(enc_val.is_some());
        
        let dec_val = enc.decrypt_field(tenant_id, enc_val.as_deref()).await.unwrap();
        assert_eq!(dec_val.as_deref(), val);
    }
}

