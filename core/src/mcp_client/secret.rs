// core/src/mcp_client/secret.rs
//
// MCP access tokens at rest. The gateway owns the keys (security/envelope_encryption.rs) and installs its cipher here
// at startup, so this crate can seal a token when a connection is stored and open it just before a request is sent.
// Everything in between (the row, the Redis tool cache) holds only the sealed form.

use std::sync::{Arc, OnceLock};

use crate::error::CoreError;

const PREFIX: &str = "enc:v1:";

#[async_trait::async_trait]
pub trait TokenCipher: Send + Sync {
    async fn encrypt(&self, scope: &str, plaintext: &str) -> Result<String, String>;
    async fn decrypt(&self, scope: &str, ciphertext: &str) -> Result<String, String>;
}

static CIPHER: OnceLock<Arc<dyn TokenCipher>> = OnceLock::new();

/// Called once at startup. Later calls are ignored.
pub fn install_cipher(cipher: Arc<dyn TokenCipher>) {
    let _ = CIPHER.set(cipher);
}

fn cipher() -> Result<&'static Arc<dyn TokenCipher>, CoreError> {
    CIPHER.get().ok_or_else(|| CoreError::Internal("MCP token encryption is not configured".to_string()))
}

/// The key scope of a connection: its workspace, or its user.
pub fn scope(tenant_id: Option<&str>, user_hash: Option<&str>) -> String {
    match tenant_id {
        Some(t) if !t.is_empty() => t.to_string(),
        _ => format!("personal:{}", user_hash.unwrap_or_default()),
    }
}

pub fn is_sealed(stored: &str) -> bool {
    stored.starts_with(PREFIX)
}

/// `enc:v1:<scope>|<ciphertext>`. The scope travels with the value so a cached copy can still be opened.
pub async fn seal(scope: &str, token: &str) -> Result<String, CoreError> {
    let ciphertext = cipher()?.encrypt(scope, token).await.map_err(CoreError::Internal)?;
    Ok(format!("{PREFIX}{scope}|{ciphertext}"))
}

pub async fn seal_opt(scope: &str, token: Option<&str>) -> Result<Option<String>, CoreError> {
    match token.filter(|t| !t.is_empty()) {
        Some(t) => Ok(Some(seal(scope, t).await?)),
        None => Ok(None),
    }
}

fn split(stored: &str) -> Option<(&str, &str)> {
    stored.strip_prefix(PREFIX)?.rsplit_once('|')
}

/// The usable token. A value stored before encryption is returned as it is; the startup sweep seals those.
pub async fn open(stored: Option<&str>) -> Result<Option<String>, CoreError> {
    let Some(stored) = stored.filter(|s| !s.is_empty()) else { return Ok(None) };
    if !is_sealed(stored) {
        return Ok(Some(stored.to_string()));
    }
    let (scope, ciphertext) = split(stored)
        .ok_or_else(|| CoreError::Internal("stored MCP token is malformed".to_string()))?;
    cipher()?.decrypt(scope, ciphertext).await.map(Some).map_err(CoreError::Internal)
}

/// Seals tokens stored in plain text before this existed, and moves marketplace keys out of `api_key_ref`, where
/// they were saved but never sent. Safe to run at every start.
pub async fn seal_stored_tokens(pg: &sqlx::PgPool) -> Result<u64, CoreError> {
    use sqlx::Row;
    let err = |e: sqlx::Error| CoreError::Internal(e.to_string());
    let rows = sqlx::query(
        "SELECT connection_id, tenant_id, user_hash, COALESCE(access_token, api_key_ref) AS access_token, refresh_token \
           FROM mcp_connections \
          WHERE access_token NOT LIKE 'enc:v1:%' OR refresh_token NOT LIKE 'enc:v1:%' OR api_key_ref IS NOT NULL",
    )
    .fetch_all(pg)
    .await
    .map_err(err)?;
    let mut sealed = 0;
    for row in rows {
        let scope = scope(
            row.get::<Option<String>, _>("tenant_id").as_deref(),
            row.get::<Option<String>, _>("user_hash").as_deref(),
        );
        let mut values = [row.get::<Option<String>, _>("access_token"), row.get::<Option<String>, _>("refresh_token")];
        for value in values.iter_mut() {
            if value.as_deref().is_some_and(|v| !is_sealed(v)) {
                *value = seal_opt(&scope, value.as_deref()).await?;
            }
        }
        let [access, refresh] = values;
        sqlx::query(
            "UPDATE mcp_connections SET access_token = $1, refresh_token = $2, api_key_ref = NULL WHERE connection_id = $3",
        )
        .bind(access)
        .bind(refresh)
        .bind(row.get::<uuid::Uuid, _>("connection_id"))
        .execute(pg)
        .await
        .map_err(err)?;
        sealed += 1;
    }
    Ok(sealed)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Reverse;

    #[async_trait::async_trait]
    impl TokenCipher for Reverse {
        async fn encrypt(&self, scope: &str, p: &str) -> Result<String, String> {
            Ok(format!("{}{}", scope.len(), p.chars().rev().collect::<String>()))
        }
        async fn decrypt(&self, scope: &str, c: &str) -> Result<String, String> {
            let body = c.strip_prefix(&scope.len().to_string()).ok_or("wrong scope")?;
            Ok(body.chars().rev().collect())
        }
    }

    #[tokio::test]
    async fn a_token_round_trips_and_is_never_stored_readable() {
        install_cipher(Arc::new(Reverse));
        let scope = scope(None, Some("user-a"));
        let sealed = seal(&scope, "my-token").await.expect("seal");
        assert!(is_sealed(&sealed) && !sealed.contains("my-token"));
        assert_eq!(open(Some(&sealed)).await.expect("open").as_deref(), Some("my-token"));
        assert_eq!(open(Some("older-plain")).await.expect("open").as_deref(), Some("older-plain"));
        assert_eq!(open(None).await.expect("open"), None);
    }
}
