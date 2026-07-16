// backend/src/integrations/secrets.rs
//
// Track 3 completion: refactored into a pluggable `SecretsBackend` trait
// — the prior version hardcoded GCP Secret Manager directly into
// `SecretsManager::fetch_from_gcp`/`set`, with "distinct from the ad hoc
// secrets.rs GCP integration" explicitly named in the backlog as what a
// "dedicated Secrets Vault" needed to fix. `SecretsManager`'s own public
// API (`new`, `from_env`, `get`, `set`, `invalidate`) is UNCHANGED —
// every existing call site (`AppState.secrets`, etc.) keeps working
// without modification; only the internals now delegate to a boxed
// backend chosen at construction time via `SECRETS_BACKEND` (gcp|vault,
// defaulting to gcp).

use std::collections::HashMap;
use tokio::sync::RwLock;
use std::sync::Arc;
use base64::Engine;

#[async_trait::async_trait]
trait SecretsBackend: Send + Sync {
    async fn fetch(&self, secret_name: &str) -> Option<String>;
    async fn store(&self, secret_name: &str, value: &str) -> bool;
}

// ── GCP Secret Manager backend (the original implementation, unchanged
//    logic, now behind the trait) ──────────────────────────────────

struct GcpSecretManagerBackend {
    project: String,
    http:    reqwest::Client,
}

impl GcpSecretManagerBackend {
    fn new(project: &str) -> Self {
        Self {
            project: project.to_string(),
            http: reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(5))
                .build()
                // Only fails on a broken TLS backend / system resolver init,
                // which is an unrecoverable process-startup environment
                // fault, not a runtime condition callers can handle.
                .expect("Failed to build HTTP client for GCP Secret Manager backend"),
        }
    }
}

async fn get_gcp_token() -> Option<String> {
    let resp = reqwest::Client::new()
        .get("http://metadata.google.internal/computeMetadata/v1/instance/service-accounts/default/token")
        .header("Metadata-Flavor", "Google")
        .timeout(std::time::Duration::from_secs(2))
        .send().await.ok()?;
    let data: serde_json::Value = resp.json().await.ok()?;
    data["access_token"].as_str().map(String::from)
}

#[async_trait::async_trait]
impl SecretsBackend for GcpSecretManagerBackend {
    async fn fetch(&self, secret_name: &str) -> Option<String> {
        let token = get_gcp_token().await?;
        let url = format!(
            "https://secretmanager.googleapis.com/v1/projects/{}/secrets/{}/versions/latest:access",
            self.project, secret_name
        );
        let resp = self.http.get(&url)
            .header("Authorization", format!("Bearer {}", token))
            .send().await.ok()?;
        let data: serde_json::Value = resp.json().await.ok()?;
        let encoded = data["payload"]["data"].as_str()?;
        let decoded = base64::engine::general_purpose::STANDARD.decode(encoded).ok()?;
        String::from_utf8(decoded).ok()
    }

    async fn store(&self, secret_name: &str, value: &str) -> bool {
        let token = match get_gcp_token().await {
            Some(t) => t,
            None    => return false,
        };
        let url = format!(
            "https://secretmanager.googleapis.com/v1/projects/{}/secrets/{}/versions:addVersion",
            self.project, secret_name
        );
        let payload = serde_json::json!({
            "payload": { "data": base64::engine::general_purpose::STANDARD.encode(value.as_bytes()) }
        });
        let resp = self.http.post(&url)
            .header("Authorization", format!("Bearer {}", token))
            .json(&payload)
            .send().await;
        resp.map(|r| r.status().is_success()).unwrap_or(false)
    }
}

// ── HashiCorp Vault backend (new — the "dedicated Secrets Vault" the
//    backlog asked for) — KV v2 secrets engine HTTP API, a stable,
//    long-documented interface (lower version-churn risk than some other
//    third-party crates added this session — this is plain reqwest
//    calls against a well-established REST API, not a Rust client crate
//    with its own breaking-change history). ─────────────────────────

struct VaultBackend {
    vault_addr:  String, // e.g. "https://vault.internal:8200"
    vault_token: String,
    mount_path:  String, // KV v2 mount, e.g. "secret"
    http:        reqwest::Client,
}

impl VaultBackend {
    fn from_env() -> Self {
        Self {
            vault_addr:  std::env::var("VAULT_ADDR").unwrap_or_else(|_| "http://127.0.0.1:8200".to_string()),
            vault_token: std::env::var("VAULT_TOKEN").unwrap_or_default(),
            mount_path:  std::env::var("VAULT_MOUNT_PATH").unwrap_or_else(|_| "secret".to_string()),
            http: reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(5))
                .build()
                // Same rationale as GcpSecretManagerBackend::new above:
                // this only fails on unrecoverable process-startup faults.
                .expect("Failed to build HTTP client for Vault backend"),
        }
    }
}

#[async_trait::async_trait]
impl SecretsBackend for VaultBackend {
    async fn fetch(&self, secret_name: &str) -> Option<String> {
        // KV v2 read path: /v1/{mount}/data/{path}
        let url = format!("{}/v1/{}/data/{}", self.vault_addr, self.mount_path, secret_name);
        let resp = self.http.get(&url)
            .header("X-Vault-Token", &self.vault_token)
            .send().await.ok()?;
        if !resp.status().is_success() {
            return None;
        }
        let data: serde_json::Value = resp.json().await.ok()?;
        data["data"]["data"]["value"].as_str().map(String::from)
    }

    async fn store(&self, secret_name: &str, value: &str) -> bool {
        // KV v2 write path: /v1/{mount}/data/{path}
        let url = format!("{}/v1/{}/data/{}", self.vault_addr, self.mount_path, secret_name);
        let payload = serde_json::json!({ "data": { "value": value } });
        let resp = self.http.post(&url)
            .header("X-Vault-Token", &self.vault_token)
            .json(&payload)
            .send().await;
        resp.map(|r| r.status().is_success()).unwrap_or(false)
    }
}

// ── Public API — unchanged surface, pluggable internals ────────────

#[derive(Clone)]
pub struct SecretsManager {
    cache:   Arc<RwLock<HashMap<String, (String, chrono::DateTime<chrono::Utc>)>>>,
    /// `None` means "local" mode — no real backend configured, falls
    /// straight through to environment variables (the existing dev-mode
    /// behavior, unchanged).
    backend: Option<Arc<dyn SecretsBackend>>,
}

impl SecretsManager {
    /// Explicit GCP-backed construction (used by from_env when
    /// `SECRETS_BACKEND` is unset or "gcp", the prior default behavior
    /// unchanged for anyone not opting into Vault).
    pub fn new(gcp_project: &str) -> Self {
        let backend: Option<Arc<dyn SecretsBackend>> = if gcp_project == "local" {
            None
        } else {
            Some(Arc::new(GcpSecretManagerBackend::new(gcp_project)))
        };
        Self { cache: Arc::new(RwLock::new(HashMap::new())), backend }
    }

    pub fn from_env() -> Self {
        let project = std::env::var("GCP_PROJECT_ID").unwrap_or_else(|_| "local".to_string());
        if project == "local" {
            return Self { cache: Arc::new(RwLock::new(HashMap::new())), backend: None };
        }

        let backend_kind = std::env::var("SECRETS_BACKEND").unwrap_or_else(|_| "gcp".to_string());
        let backend: Arc<dyn SecretsBackend> = match backend_kind.as_str() {
            "vault" => Arc::new(VaultBackend::from_env()),
            _       => Arc::new(GcpSecretManagerBackend::new(&project)),
        };
        Self { cache: Arc::new(RwLock::new(HashMap::new())), backend: Some(backend) }
    }

    /// Get a secret value. Checks in-memory cache first (5 min TTL).
    pub async fn get(&self, secret_name: &str) -> Option<String> {
        {
            let cache = self.cache.read().await;
            if let Some((value, expires_at)) = cache.get(secret_name) {
                if senti_chronos::Chronos.utc_now() < *expires_at {
                    return Some(value.clone());
                }
            }
        }

        if let Some(backend) = &self.backend {
            if let Some(value) = backend.fetch(secret_name).await {
                let mut cache = self.cache.write().await;
                cache.insert(
                    secret_name.to_string(),
                    (value.clone(), senti_chronos::Chronos.utc_now() + chrono::Duration::minutes(5)),
                );
                return Some(value);
            }
        }

        // Fallback: environment variable
        std::env::var(secret_name).ok()
    }

    /// Register a new secret (during setup/rotation)
    pub async fn set(&self, secret_name: &str, value: &str) -> bool {
        let Some(backend) = &self.backend else {
            // Local/dev mode: just cache in memory, same as before.
            let mut cache = self.cache.write().await;
            cache.insert(
                secret_name.to_string(),
                (value.to_string(), senti_chronos::Chronos.utc_now() + chrono::Duration::hours(24)),
            );
            return true;
        };
        backend.store(secret_name, value).await
    }

    pub async fn invalidate(&self, secret_name: &str) {
        let mut cache = self.cache.write().await;
        cache.remove(secret_name);
    }
}
