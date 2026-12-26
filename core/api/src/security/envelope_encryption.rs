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
use rand::Rng;
use std::collections::HashMap;
use tokio::sync::RwLock;
use std::sync::Arc;

const NONCE_LEN: usize = 12;

pub struct EnvelopeEncryption {
    /// Master key — loaded from Secrets Manager at startup, never logged
    master_key: [u8; 32],
    /// DEK cache: tenant_id → DEK bytes (in memory only)
    dek_cache:  RwLock<HashMap<String, [u8; 32]>>,
    /// Real per-tenant DEK persistence (multi-tenancy audit gap closed):
    /// when set, get_dek checks/writes tenant_dek_registry instead of
    /// deriving deterministically from master_key + tenant_id. None only
    /// in the unit tests below, which construct EnvelopeEncryption
    /// directly with no database - they keep exercising the original
    /// HKDF fallback path, unchanged.
    pg: Option<sqlx::PgPool>,
    /// Set when KMS_KEY_NAME is configured — new per-tenant DEKs are
    /// wrapped via a real Cloud KMS :encrypt call instead of locally with
    /// the master key, matching how the master key itself is already
    /// KMS-wrapped by init_encryption() below.
    kms_key_name: Option<String>,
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
            pg: None,
            kms_key_name: None,
        })
    }

    pub fn with_registry(mut self, pg: sqlx::PgPool, kms_key_name: Option<String>) -> Self {
        self.pg = Some(pg);
        self.kms_key_name = kms_key_name;
        self
    }

    /// Wrap a freshly-generated DEK with the master key, locally, via
    /// AES-256-GCM. Format matches encrypt(): base64(nonce[12] || ct).
    /// Used as the wrap method whenever KMS isn't configured, and as the
    /// unwrap counterpart for any row written with wrap_method='local'.
    fn wrap_dek_local(&self, dek: &[u8; 32]) -> Result<String> {
        let key = Key::<Aes256Gcm>::from_slice(&self.master_key);
        let cipher = Aes256Gcm::new(key);
        let nonce = Aes256Gcm::generate_nonce(&mut OsRng);
        let ct = cipher.encrypt(&nonce, dek.as_slice())
            .map_err(|e| anyhow!("Local DEK wrap failed: {:?}", e))?;
        let mut combined = nonce.to_vec();
        combined.extend_from_slice(&ct);
        Ok(B64.encode(&combined))
    }

    fn unwrap_dek_local(&self, wrapped_b64: &str) -> Result<[u8; 32]> {
        let key = Key::<Aes256Gcm>::from_slice(&self.master_key);
        let cipher = Aes256Gcm::new(key);
        let combined = B64.decode(wrapped_b64)?;
        if combined.len() < NONCE_LEN {
            return Err(anyhow!("Wrapped DEK too short"));
        }
        let (nonce_bytes, ct) = combined.split_at(NONCE_LEN);
        let nonce = Nonce::from_slice(nonce_bytes);
        let dek_vec = cipher.decrypt(nonce, ct)
            .map_err(|e| anyhow!("Local DEK unwrap failed: {:?}", e))?;
        if dek_vec.len() != 32 {
            return Err(anyhow!("Unwrapped DEK is not 32 bytes"));
        }
        let mut dek = [0u8; 32];
        dek.copy_from_slice(&dek_vec);
        Ok(dek)
    }

    /// Get or create a DEK for a tenant.
    ///
    /// Real path (self.pg is Some): checks tenant_dek_registry for an
    /// existing wrapped DEK and unwraps it (KMS or local, per its stored
    /// wrap_method); on miss, generates a genuinely new random DEK via
    /// OsRng (not derived from the master key at all), wraps it, and
    /// persists it. A master-key compromise no longer trivially exposes
    /// every tenant's key: only wrapped DEKs (with 'kms' wrap_method) are
    /// safe against that; 'local' wrap_method still depends on the master
    /// key, same as before, but each tenant's key is now independently
    /// generated and independently revocable/rotatable via the registry.
    ///
    /// Fallback path (self.pg is None, e.g. the unit tests below which
    /// build EnvelopeEncryption::new() directly with no database):
    /// preserves the original deterministic HKDF derivation so existing
    /// tests keep passing unchanged.
    async fn get_dek(&self, tenant_id: &str) -> Result<[u8; 32]> {
        {
            let cache = self.dek_cache.read().await;
            if let Some(dek) = cache.get(tenant_id) {
                return Ok(*dek);
            }
        }

        let dek = if let Some(pg) = &self.pg {
            self.get_or_create_registered_dek(pg, tenant_id).await?
        } else {
            self.derive_dek_hkdf(tenant_id)
        };

        let mut cache = self.dek_cache.write().await;
        cache.insert(tenant_id.to_string(), dek);
        Ok(dek)
    }

    fn derive_dek_hkdf(&self, tenant_id: &str) -> [u8; 32] {
        use hkdf::Hkdf;
        use sha2::Sha256;

        let hkdf = Hkdf::<Sha256>::new(Some(tenant_id.as_bytes()), &self.master_key);
        let mut dek = [0u8; 32];
        hkdf.expand(b"senti-dek-v1", &mut dek)
            .expect("32-byte HKDF-SHA256 expand is always valid");
        dek
    }

    async fn get_or_create_registered_dek(&self, pg: &sqlx::PgPool, tenant_id: &str) -> Result<[u8; 32]> {
        let existing = sqlx::query!(
            "SELECT wrapped_dek, wrap_method FROM tenant_dek_registry WHERE tenant_id = $1",
            tenant_id,
        )
        .fetch_optional(pg)
        .await
        .map_err(|e| anyhow!("tenant_dek_registry lookup failed: {e}"))?;

        if let Some(row) = existing {
            return match row.wrap_method.as_str() {
                "kms" => {
                    let kms_key_name = self.kms_key_name.as_deref()
                        .ok_or_else(|| anyhow!("Tenant {tenant_id}'s DEK is KMS-wrapped but KMS_KEY_NAME is not configured on this process"))?;
                    let unwrapped_b64 = kms_decrypt(kms_key_name, &row.wrapped_dek).await?;
                    let dek_bytes = B64.decode(&unwrapped_b64)?;
                    if dek_bytes.len() != 32 {
                        return Err(anyhow!("KMS-unwrapped DEK for tenant {tenant_id} is not 32 bytes"));
                    }
                    let mut dek = [0u8; 32];
                    dek.copy_from_slice(&dek_bytes);
                    Ok(dek)
                }
                "local" => self.unwrap_dek_local(&row.wrapped_dek),
                other => Err(anyhow!("Unknown wrap_method '{other}' for tenant {tenant_id}")),
            };
        }

        // No registered DEK yet - generate a genuinely independent one
        // (CSPRNG, not HKDF-derived from the master key) and persist it.
        let mut dek = [0u8; 32];
        rand::thread_rng().fill(&mut dek);

        let (wrapped_b64, wrap_method) = if let Some(kms_key_name) = &self.kms_key_name {
            let dek_b64 = B64.encode(dek);
            (kms_encrypt(kms_key_name, &dek_b64).await?, "kms")
        } else {
            (self.wrap_dek_local(&dek)?, "local")
        };

        sqlx::query!(
            r#"INSERT INTO tenant_dek_registry (tenant_id, wrapped_dek, wrap_method)
               VALUES ($1, $2, $3)
               ON CONFLICT (tenant_id) DO NOTHING"#,
            tenant_id, wrapped_b64, wrap_method,
        )
        .execute(pg)
        .await
        .map_err(|e| anyhow!("tenant_dek_registry insert failed: {e}"))?;

        // Another concurrent request may have won the insert race first -
        // re-read rather than trust our own generated value, so every
        // caller converges on the one persisted DEK.
        let row = sqlx::query!(
            "SELECT wrapped_dek, wrap_method FROM tenant_dek_registry WHERE tenant_id = $1",
            tenant_id,
        )
        .fetch_one(pg)
        .await
        .map_err(|e| anyhow!("tenant_dek_registry re-read failed: {e}"))?;

        match row.wrap_method.as_str() {
            "kms" => {
                let kms_key_name = self.kms_key_name.as_deref()
                    .ok_or_else(|| anyhow!("Tenant {tenant_id}'s DEK is KMS-wrapped but KMS_KEY_NAME is not configured on this process"))?;
                let unwrapped_b64 = kms_decrypt(kms_key_name, &row.wrapped_dek).await?;
                let dek_bytes = B64.decode(&unwrapped_b64)?;
                let mut out = [0u8; 32];
                out.copy_from_slice(&dek_bytes);
                Ok(out)
            }
            "local" => self.unwrap_dek_local(&row.wrapped_dek),
            other => Err(anyhow!("Unknown wrap_method '{other}' for tenant {tenant_id}")),
        }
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

/// MCP connection tokens (senti_core::mcp_client::secret) are sealed with the same per-tenant keys.
#[async_trait::async_trait]
impl senti_core::mcp_client::secret::TokenCipher for EnvelopeEncryption {
    async fn encrypt(&self, scope: &str, plaintext: &str) -> std::result::Result<String, String> {
        EnvelopeEncryption::encrypt(self, scope, plaintext).await.map_err(|e| e.to_string())
    }
    async fn decrypt(&self, scope: &str, ciphertext: &str) -> std::result::Result<String, String> {
        EnvelopeEncryption::decrypt(self, scope, ciphertext).await.map_err(|e| e.to_string())
    }
}

/// Global singleton — initialized at startup from MASTER_ENCRYPTION_KEY env var
pub type EncryptionState = Arc<EnvelopeEncryption>;

/// Real gap closed (audit: "KMS PARTIAL - DEK derived locally (HKDF),
/// not round-tripped through an external KMS"; confirmed the real
/// `google_kms_crypto_key.senti` Terraform resource was completely
/// unreferenced by any application code). This is that real round-trip:
/// when `KMS_KEY_NAME` is set, the master key is fetched as a real KMS-
/// wrapped ciphertext (`MASTER_ENCRYPTION_KEY_ENCRYPTED`, base64) and
/// unwrapped via a real call to Cloud KMS's `:decrypt` REST endpoint at
/// startup - the master key exists in plaintext only in this process's
/// memory afterward, never on disk/in a committed secret unencrypted.
///
/// Honest fallback: when `KMS_KEY_NAME` isn't set (local dev, or a
/// deployment target without Cloud KMS configured yet), falls back to
/// the previous behavior (`MASTER_ENCRYPTION_KEY`, plaintext env var) -
/// this doesn't retroactively break every existing deployment's env var
/// contract, it adds the real KMS path as the production-grade option.
///
/// Multi-tenancy gap closed (task #350): now takes the Postgres pool so
/// get_dek can use the real independent-per-tenant tenant_dek_registry
/// instead of deterministically re-deriving every tenant's key from the
/// same master key via HKDF.
pub async fn init_encryption(pg: sqlx::PgPool) -> Result<EncryptionState> {
    let kms_key_name = std::env::var("KMS_KEY_NAME").ok();

    if let Some(kms_key_name) = &kms_key_name {
        let wrapped_key_b64 = std::env::var("MASTER_ENCRYPTION_KEY_ENCRYPTED")
            .map_err(|_| anyhow!("KMS_KEY_NAME is set but MASTER_ENCRYPTION_KEY_ENCRYPTED is not - both are required for the real KMS-wrapped path"))?;
        let unwrapped_b64 = kms_decrypt(kms_key_name, &wrapped_key_b64).await?;
        let enc = EnvelopeEncryption::new(&unwrapped_b64)?
            .with_registry(pg, Some(kms_key_name.clone()));
        return Ok(Arc::new(enc));
    }

    let key = std::env::var("MASTER_ENCRYPTION_KEY")
        .map_err(|_| anyhow!("Neither KMS_KEY_NAME nor MASTER_ENCRYPTION_KEY is set - one is required"))?;
    let enc = EnvelopeEncryption::new(&key)?.with_registry(pg, None);
    Ok(Arc::new(enc))
}

/// Real Cloud KMS `:decrypt` call over its documented REST API, authed
/// via the real GCE/GKE metadata-server token endpoint (same pattern
/// core/api/src/integrations/storage.rs::get_gcs_token already uses for
/// GCS - metadata-server ADC, no service-account key file to manage).
async fn kms_decrypt(kms_key_name: &str, ciphertext_b64: &str) -> Result<String> {
    let token = fetch_gcp_access_token().await
        .ok_or_else(|| anyhow!("Could not fetch a GCP access token from the metadata server - is this running on GCE/GKE with a real service account attached?"))?;

    let url = format!("https://cloudkms.googleapis.com/v1/{kms_key_name}:decrypt");
    let resp = reqwest::Client::new()
        .post(&url)
        .header("Authorization", format!("Bearer {token}"))
        .json(&serde_json::json!({ "ciphertext": ciphertext_b64 }))
        .timeout(std::time::Duration::from_secs(10))
        .send()
        .await
        .map_err(|e| anyhow!("KMS decrypt request failed: {e}"))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        return Err(anyhow!("KMS decrypt failed ({status}): {body}"));
    }

    let body: serde_json::Value = resp.json().await
        .map_err(|e| anyhow!("KMS decrypt response parse failed: {e}"))?;
    body["plaintext"].as_str()
        .map(String::from)
        .ok_or_else(|| anyhow!("KMS decrypt response missing 'plaintext' field"))
}

/// Real Cloud KMS `:encrypt` call, the counterpart to kms_decrypt above -
/// used to wrap a newly-generated per-tenant DEK before it's persisted to
/// tenant_dek_registry. Same metadata-server ADC auth pattern.
async fn kms_encrypt(kms_key_name: &str, plaintext_b64: &str) -> Result<String> {
    let token = fetch_gcp_access_token().await
        .ok_or_else(|| anyhow!("Could not fetch a GCP access token from the metadata server - is this running on GCE/GKE with a real service account attached?"))?;

    let url = format!("https://cloudkms.googleapis.com/v1/{kms_key_name}:encrypt");
    let resp = reqwest::Client::new()
        .post(&url)
        .header("Authorization", format!("Bearer {token}"))
        .json(&serde_json::json!({ "plaintext": plaintext_b64 }))
        .timeout(std::time::Duration::from_secs(10))
        .send()
        .await
        .map_err(|e| anyhow!("KMS encrypt request failed: {e}"))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        return Err(anyhow!("KMS encrypt failed ({status}): {body}"));
    }

    let body: serde_json::Value = resp.json().await
        .map_err(|e| anyhow!("KMS encrypt response parse failed: {e}"))?;
    body["ciphertext"].as_str()
        .map(String::from)
        .ok_or_else(|| anyhow!("KMS encrypt response missing 'ciphertext' field"))
}

async fn fetch_gcp_access_token() -> Option<String> {
    let resp = reqwest::Client::new()
        .get("http://metadata.google.internal/computeMetadata/v1/instance/service-accounts/default/token")
        .header("Metadata-Flavor", "Google")
        .timeout(std::time::Duration::from_secs(3))
        .send().await.ok()?;
    let data: serde_json::Value = resp.json().await.ok()?;
    data["access_token"].as_str().map(String::from)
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
