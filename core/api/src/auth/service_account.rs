// core/api/src/auth/service_account.rs
//
// Real machine-to-machine auth principal. Audit gap: "No service_account
// table/files anywhere" - and, found while closing it, a more serious
// real gap: core/api/src/api/handlers/ledger.rs's /internal/ledger/post
// and /internal/ledger/reverse had ZERO authentication - any caller
// reaching the route could post arbitrary GL journal entries with only
// the network boundary as a backstop. This extractor is now required on
// both, replacing "no auth at all" with a real credential check.
//
// Same SHA-256-hash-at-rest discipline as api/handlers/developer.rs's
// customer API keys (raw secret shown once at creation, never stored) -
// deliberately a separate table/extractor from customer API keys rather
// than reusing AuthUser, since a service account is a distinct principal
// type (a machine calling on its own behalf, not a customer/user tier)
// and forcing it through UserTier's personal/business/institutional
// enum would misrepresent what it actually is.

use axum::{async_trait, extract::FromRequestParts, http::request::Parts};
use sha2::{Digest, Sha256};
use crate::{AppState, error::AppError};

#[derive(Debug, Clone)]
pub struct ServiceAccount {
    pub service_account_id: uuid::Uuid,
    pub name:                String,
    pub tenant_id:           Option<String>,
    pub scopes:               Vec<String>,
}

#[async_trait]
impl FromRequestParts<AppState> for ServiceAccount {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        let key = parts.headers.get("X-Service-Account-Key")
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| AppError::Auth("Missing X-Service-Account-Key header".to_string()))?;

        let mut hasher = Sha256::new();
        hasher.update(key.as_bytes());
        let secret_hash = format!("{:x}", hasher.finalize());

        let row = sqlx::query!(
            r#"SELECT service_account_id, name, tenant_id, scopes
               FROM service_accounts WHERE secret_hash = $1 AND active = TRUE"#,
            secret_hash,
        )
        .fetch_optional(&state.pg_owner)   // key lookup happens before any tenant is known
        .await
        .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?
        .ok_or_else(|| AppError::Auth("Invalid or inactive service account key".to_string()))?;

        // Fire-and-forget last-used tracking - same discipline as this
        // codebase's other auth paths (e.g. developer.rs's API key
        // validation): auth must never block or fail on a bookkeeping
        // write.
        let pg = state.pg_owner.clone();
        let sa_id = row.service_account_id;
        tokio::spawn(async move {
            let _ = sqlx::query!("UPDATE service_accounts SET last_used_at = NOW() WHERE service_account_id = $1", sa_id)
                .execute(&pg).await;
        });

        Ok(ServiceAccount {
            service_account_id: row.service_account_id,
            name:                row.name,
            tenant_id:           row.tenant_id,
            scopes:              row.scopes,
        })
    }
}
