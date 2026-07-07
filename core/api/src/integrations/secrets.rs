// backend/src/integrations/secrets.rs

use std::collections::HashMap;
use tokio::sync::RwLock;
use std::sync::Arc;
use base64::Engine;

/// Secrets manager abstraction.
/// Primary: Google Secret Manager
/// Fallback: environment variables (dev only)
#[derive(Clone)]
pub struct SecretsManager {
    cache:   Arc<RwLock<HashMap<String, (String, chrono::DateTime<chrono::Utc>)>>>,
    project: String,
    http:    reqwest::Client,
}

impl SecretsManager {
    pub fn new(gcp_project: &str) -> Self {
        Self {
            cache:   Arc::new(RwLock::new(HashMap::new())),
            project: gcp_project.to_string(),
            http:    reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(5))
                .build()
                .unwrap(),
        }
    }

    pub fn from_env() -> Self {
        let project = std::env::var("GCP_PROJECT_ID").unwrap_or_else(|_| "local".to_string());
        Self::new(&project)
    }

    /// Get a secret value. Checks Redis-like in-memory cache first (5 min TTL).
    pub async fn get(&self, secret_name: &str) -> Option<String> {
        // Check in-memory cache (5 min TTL)
        {
            let cache = self.cache.read().await;
            if let Some((value, expires_at)) = cache.get(secret_name) {
                if senti_chronos::Chronos.utc_now() < *expires_at {
                    return Some(value.clone());
                }
            }
        }

        // Try GCP Secret Manager
        if self.project != "local" {
            if let Some(value) = self.fetch_from_gcp(secret_name).await {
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

    async fn fetch_from_gcp(&self, secret_name: &str) -> Option<String> {
        let token = get_gcs_token_sync().await?;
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

    /// Register a new secret (during setup/rotation)
    pub async fn set(&self, secret_name: &str, value: &str) -> bool {
        if self.project == "local" {
            // In dev: just cache in memory
            let mut cache = self.cache.write().await;
            cache.insert(
                secret_name.to_string(),
                (value.to_string(), senti_chronos::Chronos.utc_now() + chrono::Duration::hours(24)),
            );
            return true;
        }
        // GCP: create/update secret version
        let token = match get_gcs_token_sync().await {
            Some(t) => t,
            None    => return false,
        };
        let url = format!(
            "https://secretmanager.googleapis.com/v1/projects/{}/secrets/{}/versions:addVersion",
            self.project, secret_name
        );
        let payload = serde_json::json!({
            "payload": {
                "data": base64::engine::general_purpose::STANDARD.encode(value.as_bytes())
            }
        });
        let resp = self.http.post(&url)
            .header("Authorization", format!("Bearer {}", token))
            .json(&payload)
            .send().await;
        resp.map(|r| r.status().is_success()).unwrap_or(false)
    }

    pub async fn invalidate(&self, secret_name: &str) {
        let mut cache = self.cache.write().await;
        cache.remove(secret_name);
    }
}

async fn get_gcs_token_sync() -> Option<String> {
    let resp = reqwest::Client::new()
        .get("http://metadata.google.internal/computeMetadata/v1/instance/service-accounts/default/token")
        .header("Metadata-Flavor", "Google")
        .timeout(std::time::Duration::from_secs(2))
        .send().await.ok()?;
    let data: serde_json::Value = resp.json().await.ok()?;
    data["access_token"].as_str().map(String::from)
}
