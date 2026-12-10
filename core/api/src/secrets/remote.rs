//! Network secret providers for boot loading: Google Secret Manager and HashiCorp Vault KV v2. Plain reqwest calls
//! (no cloud SDK crates), the same pattern as `integrations::storage` / `security::envelope_encryption`.
//!
//! Errors name the provider, path and HTTP status only: never a secret value or a token.

use std::collections::HashMap;
use std::time::Duration;

use base64::Engine;

use super::SecretsError;

const METADATA: &str = "http://metadata.google.internal/computeMetadata/v1";

fn http() -> Result<reqwest::Client, SecretsError> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()
        .map_err(|e| SecretsError(format!("cannot build HTTP client for the secret provider: {e}")))
}

async fn metadata_get(client: &reqwest::Client, path: &str) -> Result<reqwest::Response, SecretsError> {
    client
        .get(format!("{METADATA}/{path}"))
        .header("Metadata-Flavor", "Google")
        .timeout(Duration::from_secs(2))
        .send()
        .await
        .map_err(|_| SecretsError("gcp: the GCE/GKE metadata server is unreachable (not running on GCP?)".into()))
}

/// Google Secret Manager: secret id = `GCP_SECRET_PREFIX` + NAME (e.g. `senti-prod-JWT_SECRET`), version `latest`
/// (override with `GCP_SECRET_VERSION`). Project from `GCP_PROJECT_ID` / `GOOGLE_CLOUD_PROJECT`, else the metadata
/// server. A secret that does not exist (404) is simply absent; any other failure is an error.
pub async fn fetch_gcp(
    names: &[String],
    get: &dyn Fn(&str) -> Option<String>,
) -> Result<HashMap<String, String>, SecretsError> {
    let client = http()?;
    let token_resp = metadata_get(&client, "instance/service-accounts/default/token").await?;
    if !token_resp.status().is_success() {
        return Err(SecretsError(format!("gcp: metadata token request returned {}", token_resp.status())));
    }
    let token_json: serde_json::Value = token_resp
        .json()
        .await
        .map_err(|_| SecretsError("gcp: metadata token response is not JSON".into()))?;
    let token = token_json["access_token"]
        .as_str()
        .ok_or_else(|| SecretsError("gcp: metadata token response has no access_token".into()))?
        .to_string();

    let project = match get("GCP_PROJECT_ID").or_else(|| get("GOOGLE_CLOUD_PROJECT")).filter(|p| !p.is_empty() && p != "local") {
        Some(p) => p,
        None => {
            let resp = metadata_get(&client, "project/project-id").await?;
            resp.text().await.map_err(|_| SecretsError("gcp: cannot read project id from metadata".into()))?
        }
    };
    let prefix = get("GCP_SECRET_PREFIX").unwrap_or_default();
    let version = get("GCP_SECRET_VERSION").filter(|v| !v.is_empty()).unwrap_or_else(|| "latest".to_string());

    let mut out = HashMap::new();
    for name in names {
        let secret_id = format!("{prefix}{name}");
        let url = format!(
            "https://secretmanager.googleapis.com/v1/projects/{project}/secrets/{secret_id}/versions/{version}:access"
        );
        let resp = client
            .get(&url)
            .bearer_auth(&token)
            .send()
            .await
            .map_err(|e| SecretsError(format!("gcp: request for secret {secret_id} failed ({})", e.without_url())))?;
        let status = resp.status();
        if status == reqwest::StatusCode::NOT_FOUND {
            continue;
        }
        if !status.is_success() {
            return Err(SecretsError(format!("gcp: secret {secret_id} returned {status}")));
        }
        let body: serde_json::Value = resp
            .json()
            .await
            .map_err(|_| SecretsError(format!("gcp: secret {secret_id} response is not JSON")))?;
        let encoded = body["payload"]["data"]
            .as_str()
            .ok_or_else(|| SecretsError(format!("gcp: secret {secret_id} has no payload")))?;
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(encoded)
            .map_err(|_| SecretsError(format!("gcp: secret {secret_id} payload is not base64")))?;
        let value =
            String::from_utf8(bytes).map_err(|_| SecretsError(format!("gcp: secret {secret_id} is not UTF-8")))?;
        out.insert(name.clone(), value);
    }
    Ok(out)
}

/// Vault token: `VAULT_TOKEN`, `VAULT_TOKEN_FILE`, or Kubernetes auth (`VAULT_K8S_ROLE`, service-account JWT at
/// `VAULT_K8S_TOKEN_PATH`, auth mount `VAULT_K8S_MOUNT`, default `kubernetes`).
async fn vault_token(
    client: &reqwest::Client,
    addr: &str,
    namespace: Option<&str>,
    get: &dyn Fn(&str) -> Option<String>,
) -> Result<String, SecretsError> {
    if let Some(t) = get("VAULT_TOKEN").filter(|t| !t.is_empty()) {
        return Ok(t);
    }
    if let Some(path) = get("VAULT_TOKEN_FILE").filter(|p| !p.is_empty()) {
        return super::read_secret_file(std::path::Path::new(&path))
            .map(|t| t.trim().to_string())
            .map_err(|e| SecretsError(format!("vault: VAULT_TOKEN_FILE cannot be read ({})", e.kind())));
    }
    let Some(role) = get("VAULT_K8S_ROLE").filter(|r| !r.is_empty()) else {
        return Err(SecretsError(
            "vault: no credentials (set VAULT_TOKEN, VAULT_TOKEN_FILE or VAULT_K8S_ROLE for Kubernetes auth)".into(),
        ));
    };
    let jwt_path = get("VAULT_K8S_TOKEN_PATH")
        .filter(|p| !p.is_empty())
        .unwrap_or_else(|| "/var/run/secrets/kubernetes.io/serviceaccount/token".to_string());
    let jwt = super::read_secret_file(std::path::Path::new(&jwt_path))
        .map_err(|e| SecretsError(format!("vault: Kubernetes service-account token cannot be read ({})", e.kind())))?;
    let mount = get("VAULT_K8S_MOUNT").filter(|m| !m.is_empty()).unwrap_or_else(|| "kubernetes".to_string());
    let mut req = client
        .post(format!("{addr}/v1/auth/{mount}/login"))
        .json(&serde_json::json!({ "role": role, "jwt": jwt.trim() }));
    if let Some(ns) = namespace {
        req = req.header("X-Vault-Namespace", ns);
    }
    let resp = req
        .send()
        .await
        .map_err(|e| SecretsError(format!("vault: Kubernetes login failed ({})", e.without_url())))?;
    if !resp.status().is_success() {
        return Err(SecretsError(format!("vault: Kubernetes login returned {}", resp.status())));
    }
    let body: serde_json::Value =
        resp.json().await.map_err(|_| SecretsError("vault: Kubernetes login response is not JSON".into()))?;
    body["auth"]["client_token"]
        .as_str()
        .map(String::from)
        .ok_or_else(|| SecretsError("vault: Kubernetes login response has no client_token".into()))
}

/// HashiCorp Vault KV v2: one secret document at `VAULT_MOUNT_PATH` (default `secret`) / `VAULT_SECRET_PATH` (default
/// `senti`), whose keys are the secret names (`vault kv put secret/senti JWT_SECRET=... DATABASE_URL=...`).
pub async fn fetch_vault(
    names: &[String],
    get: &dyn Fn(&str) -> Option<String>,
) -> Result<HashMap<String, String>, SecretsError> {
    let addr = get("VAULT_ADDR")
        .filter(|a| !a.is_empty())
        .ok_or_else(|| SecretsError("vault: VAULT_ADDR is not set".into()))?;
    let addr = addr.trim_end_matches('/').to_string();
    let namespace = get("VAULT_NAMESPACE").filter(|n| !n.is_empty());
    let mount = get("VAULT_MOUNT_PATH").filter(|m| !m.is_empty()).unwrap_or_else(|| "secret".to_string());
    let path = get("VAULT_SECRET_PATH").filter(|p| !p.is_empty()).unwrap_or_else(|| "senti".to_string());

    let client = http()?;
    let token = vault_token(&client, &addr, namespace.as_deref(), get).await?;

    let mut req = client
        .get(format!("{addr}/v1/{}/data/{}", mount.trim_matches('/'), path.trim_matches('/')))
        .header("X-Vault-Token", token);
    if let Some(ns) = namespace.as_deref() {
        req = req.header("X-Vault-Namespace", ns);
    }
    let resp = req
        .send()
        .await
        .map_err(|e| SecretsError(format!("vault: read of {mount}/{path} failed ({})", e.without_url())))?;
    let status = resp.status();
    if status == reqwest::StatusCode::NOT_FOUND {
        return Err(SecretsError(format!("vault: secret {mount}/{path} does not exist")));
    }
    if !status.is_success() {
        return Err(SecretsError(format!("vault: read of {mount}/{path} returned {status}")));
    }
    let body: serde_json::Value =
        resp.json().await.map_err(|_| SecretsError("vault: response is not JSON".into()))?;
    let data = body["data"]["data"]
        .as_object()
        .ok_or_else(|| SecretsError(format!("vault: {mount}/{path} is not a KV v2 secret")))?;
    Ok(names
        .iter()
        .filter_map(|n| data.get(n).and_then(|v| v.as_str()).map(|v| (n.clone(), v.to_string())))
        .collect())
}
