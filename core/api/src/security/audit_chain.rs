// backend/src/security/audit_chain.rs
// Tamper-evident audit log — append-only with SHA-256 hash chaining
// Each log entry includes the hash of the previous entry.
// Breaks in the chain are detectable by the verify_chain() function.
// OWASP ASVS V7.3.1 compliant.

use sha2::{Sha256, Digest};
use sqlx::{PgPool, Row};
use chrono::{DateTime, Utc, SecondsFormat};
use serde::{Serialize, Deserialize};
use anyhow::Result;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AuditEntry {
    pub entry_id:     String,
    pub tenant_id:    String,
    pub user_id:      String,
    pub action:       String,
    pub resource:     String,
    pub resource_id:  String,
    pub details:      serde_json::Value,
    pub ip_address:   String,
    pub trace_id:     String,
    pub created_at:   DateTime<Utc>,
    pub prev_hash:    String,   // hash of the previous entry
    pub entry_hash:   String,   // hash of this entry (for next entry's prev_hash)
}

/// Compute the hash of an audit entry's content.
fn compute_entry_hash(
    entry_id:    &str,
    tenant_id:   &str,
    user_id:     &str,
    action:      &str,
    resource:    &str,
    resource_id: &str,
    details:     &str,
    created_at:  &str,
    prev_hash:   &str,
) -> String {
    let mut hasher = Sha256::new();
    hasher.update(entry_id.as_bytes());
    hasher.update(b"|");
    hasher.update(tenant_id.as_bytes());
    hasher.update(b"|");
    hasher.update(user_id.as_bytes());
    hasher.update(b"|");
    hasher.update(action.as_bytes());
    hasher.update(b"|");
    hasher.update(resource.as_bytes());
    hasher.update(b"|");
    hasher.update(resource_id.as_bytes());
    hasher.update(b"|");
    hasher.update(details.as_bytes());
    hasher.update(b"|");
    hasher.update(created_at.as_bytes());
    hasher.update(b"|");
    hasher.update(prev_hash.as_bytes());
    hex::encode(hasher.finalize())
}

pub struct AuditChain {
    pool: PgPool,
}

impl AuditChain {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Append a tamper-evident entry to the audit log.
    pub async fn log(
        &self,
        tenant_id:   &str,
        user_id:     &str,
        action:      &str,
        resource:    &str,
        resource_id: &str,
        details:     serde_json::Value,
        ip_address:  &str,
        trace_id:    &str,
    ) -> Result<String> {
        let entry_id   = Uuid::new_v4().to_string();
        let created_at = senti_chronos::Chronos.utc_now();
        let created_at_str = created_at.to_rfc3339_opts(SecondsFormat::Micros, true);
        let details_str = details.to_string();

        // Fetch the hash of the previous entry for this tenant using plain sqlx
        let prev_hash: String = sqlx::query_scalar::<_, String>(
            r#"SELECT entry_hash FROM audit_chain_log
               WHERE tenant_id = $1
               ORDER BY created_at DESC LIMIT 1"#,
        )
        .bind(tenant_id)
        .fetch_optional(&self.pool)
        .await?
        .unwrap_or_else(|| "GENESIS".to_string());

        let entry_hash = compute_entry_hash(
            &entry_id, tenant_id, user_id, action, resource,
            resource_id, &details_str, &created_at_str, &prev_hash,
        );

        sqlx::query(
            r#"INSERT INTO audit_chain_log
               (entry_id, tenant_id, user_id, action, resource, resource_id,
                details, ip_address, trace_id, created_at, prev_hash, entry_hash)
               VALUES ($1,$2,$3,$4,$5,$6,$7::jsonb,$8,$9,$10,$11,$12)"#,
        )
        .bind(&entry_id)
        .bind(tenant_id)
        .bind(user_id)
        .bind(action)
        .bind(resource)
        .bind(resource_id)
        .bind(details)
        .bind(ip_address)
        .bind(trace_id)
        .bind(created_at)
        .bind(&prev_hash)
        .bind(&entry_hash)
        .execute(&self.pool)
        .await?;

        Ok(entry_id)
    }

    /// Verify the entire audit chain for a tenant.
    /// Returns (total, broken_at) — if broken_at is Some, chain is tampered.
    pub async fn verify_chain(&self, tenant_id: &str) -> Result<ChainVerificationResult> {
        let rows = sqlx::query(
            r#"SELECT entry_id, tenant_id, user_id, action, resource, resource_id,
                      details, ip_address, trace_id, created_at,
                      prev_hash, entry_hash
               FROM audit_chain_log
               WHERE tenant_id = $1
               ORDER BY created_at ASC"#,
        )
        .bind(tenant_id)
        .fetch_all(&self.pool)
        .await?;

        let mut prev_hash    = "GENESIS".to_string();
        let mut broken_at    = None;
        let total            = rows.len();

        for row in &rows {
            let entry_id: String = row.get("entry_id");
            let tenant_id_val: String = row.get("tenant_id");
            let user_id: Option<String> = row.get("user_id");
            let action: String = row.get("action");
            let resource: Option<String> = row.get("resource");
            let resource_id: Option<String> = row.get("resource_id");
            let details: serde_json::Value = row.get("details");
            let created_at: DateTime<Utc> = row.get("created_at");
            let entry_hash: String = row.get("entry_hash");

            let created_at_str = created_at.to_rfc3339_opts(SecondsFormat::Micros, true);
            let details_str = details.to_string();
            let expected_hash = compute_entry_hash(
                &entry_id, &tenant_id_val,
                user_id.as_deref().unwrap_or(""),
                &action,
                resource.as_deref().unwrap_or(""),
                resource_id.as_deref().unwrap_or(""),
                &details_str,
                &created_at_str,
                &prev_hash,
            );

            if expected_hash != entry_hash {
                #[cfg(test)]
                println!(
                    "HASH MISMATCH on entry {}:\n  expected: {}\n  actual  : {}\n  fields used:\n    entry_id: {}\n    tenant_id: {}\n    user_id: {}\n    action: {}\n    resource: {}\n    resource_id: {}\n    details_str: {}\n    created_at_str: {}\n    prev_hash: {}",
                    entry_id, expected_hash, entry_hash,
                    entry_id, tenant_id_val, user_id.as_deref().unwrap_or(""),
                    action, resource.as_deref().unwrap_or(""), resource_id.as_deref().unwrap_or(""),
                    details_str, created_at_str, prev_hash
                );
                broken_at = Some(entry_id.clone());
                break;
            }
            prev_hash = entry_hash.clone();
        }

        Ok(ChainVerificationResult {
            tenant_id:  tenant_id.to_string(),
            total,
            intact:     broken_at.is_none(),
            broken_at,
        })
    }
}

#[derive(Debug, Serialize)]
pub struct ChainVerificationResult {
    pub tenant_id: String,
    pub total:     usize,
    pub intact:    bool,
    pub broken_at: Option<String>,
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    use super::*;

    #[sqlx::test]
    async fn test_audit_chain_intact(pool: PgPool) {
        sqlx::query(
            r#"CREATE TABLE IF NOT EXISTS audit_chain_log (
                entry_id     TEXT        PRIMARY KEY,
                tenant_id    TEXT        NOT NULL,
                user_id      TEXT        NOT NULL,
                action       TEXT        NOT NULL,
                resource     TEXT        NOT NULL,
                resource_id  TEXT        NOT NULL,
                details      JSONB       NOT NULL DEFAULT '{}',
                ip_address   TEXT        NOT NULL,
                trace_id     TEXT        NOT NULL,
                created_at   TIMESTAMPTZ NOT NULL DEFAULT NOW(),
                prev_hash    TEXT        NOT NULL,
                entry_hash   TEXT        NOT NULL
            );"#
        )
        .execute(&pool)
        .await
        .unwrap();

        let chain = AuditChain::new(pool);
        let tenant_id = "tenant_123";

        let details1 = serde_json::json!({"info": "first log"});
        let id1 = chain.log(tenant_id, "user1", "create", "asset", "asset_1", details1, "127.0.0.1", "trace1").await.unwrap();
        assert!(!id1.is_empty());

        let details2 = serde_json::json!({"info": "second log"});
        let id2 = chain.log(tenant_id, "user1", "update", "asset", "asset_1", details2, "127.0.0.1", "trace1").await.unwrap();
        assert!(!id2.is_empty());

        let verify = chain.verify_chain(tenant_id).await.unwrap();
        assert_eq!(verify.total, 2);
        assert!(verify.intact);
        assert!(verify.broken_at.is_none());
    }
}
