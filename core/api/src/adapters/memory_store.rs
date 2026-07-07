use async_trait::async_trait;
use senti_core::ports::memory_store::{MemoryStore, SessionData, UserProfile, ValidatedFacts, DecisionRecord};
use senti_core::error::MemoryError;
use sqlx::{PgPool, Row};
use std::sync::Arc;
use deadpool_redis::Pool;

pub struct PostgresRedisMemoryStore {
    pub pg:    PgPool,
    pub redis: Arc<Pool>,
}

#[async_trait]
impl MemoryStore for PostgresRedisMemoryStore {
    async fn read_session(&self, user_hash: &str) -> Result<Option<SessionData>, MemoryError> {
        let mut conn = self.redis.get().await.map_err(|e| MemoryError::ReadError(e.to_string()))?;
        let key = format!("session:{}", user_hash);
        let val: Option<String> = deadpool_redis::redis::cmd("GET")
            .arg(&key)
            .query_async(&mut conn)
            .await
            .map_err(|e| MemoryError::ReadError(e.to_string()))?;

        match val {
            Some(s) => {
                let data: SessionData = serde_json::from_str(&s)
                    .map_err(|e| MemoryError::ReadError(e.to_string()))?;
                Ok(Some(data))
            }
            None => Ok(None),
        }
    }

    async fn write_session(&self, user_hash: &str, data: &SessionData) -> Result<(), MemoryError> {
        let mut conn = self.redis.get().await.map_err(|e| MemoryError::WriteError(e.to_string()))?;
        let key = format!("session:{}", user_hash);
        let val = serde_json::to_string(data)
            .map_err(|e| MemoryError::WriteError(e.to_string()))?;
        deadpool_redis::redis::cmd("SET")
            .arg(&key)
            .arg(&val)
            .query_async::<_, ()>(&mut conn)
            .await
            .map_err(|e| MemoryError::WriteError(e.to_string()))?;
        Ok(())
    }

    async fn read_profile(&self, user_hash: &str) -> Result<Option<UserProfile>, MemoryError> {
        let row = sqlx::query("SELECT core_facts, updated_at FROM user_memory WHERE user_hash = $1")
            .bind(user_hash)
            .fetch_optional(&self.pg)
            .await
            .map_err(|e| MemoryError::ReadError(e.to_string()))?;

        match row {
            Some(r) => {
                let facts_val: serde_json::Value = r.try_get("core_facts")
                    .map_err(|e| MemoryError::ReadError(e.to_string()))?;
                let mut profile: UserProfile = serde_json::from_value(facts_val)
                    .unwrap_or_default();
                profile.user_hash = user_hash.to_string();
                let updated_at: chrono::DateTime<chrono::Utc> = r.try_get("updated_at")
                    .map_err(|e| MemoryError::ReadError(e.to_string()))?;
                profile.updated_at = Some(updated_at);
                Ok(Some(profile))
            }
            None => Ok(None),
        }
    }

    async fn write_profile(&self, user_hash: &str, facts: &ValidatedFacts) -> Result<(), MemoryError> {
        let mut profile = match self.read_profile(user_hash).await? {
            Some(p) => p,
            None => UserProfile {
                user_hash: user_hash.to_string(),
                ..Default::default()
            },
        };

        for (k, v) in &facts.facts {
            match k.as_str() {
                "monthly_income_kes" => {
                    if let Some(val) = v.as_f64() {
                        profile.monthly_income_kes = Some(val);
                    }
                }
                "employment_type" => {
                    if let Some(val) = v.as_str() {
                        profile.employment_type = Some(val.to_string());
                    }
                }
                "language_preference" => {
                    if let Some(val) = v.as_str() {
                        profile.language_preference = Some(val.to_string());
                    }
                }
                "risk_tolerance" => {
                    if let Some(val) = v.as_str() {
                        profile.risk_tolerance = Some(val.to_string());
                    }
                }
                "primary_goal" => {
                    if let Some(val) = v.as_str() {
                        profile.primary_goal = Some(val.to_string());
                    }
                }
                _ => {
                    profile.domain_facts.insert(k.clone(), v.clone());
                }
            }
        }

        let facts_json = serde_json::to_value(&profile)
            .map_err(|e| MemoryError::WriteError(e.to_string()))?;

        sqlx::query(
            "INSERT INTO user_memory (user_hash, core_facts, updated_at) \
             VALUES ($1, $2, NOW()) \
             ON CONFLICT (user_hash) \
             DO UPDATE SET core_facts = $2, updated_at = NOW()"
        )
        .bind(user_hash)
        .bind(facts_json)
        .execute(&self.pg)
        .await
        .map_err(|e| MemoryError::WriteError(e.to_string()))?;

        Ok(())
    }

    async fn read_decisions(
        &self,
        user_hash: &str,
        intent:    &str,
        limit:     usize,
    ) -> Result<Vec<DecisionRecord>, MemoryError> {
        let rows = sqlx::query(
            "SELECT id, user_hash, tenant_id, intent, inputs, outputs, source, created_at \
             FROM decision_records \
             WHERE user_hash = $1 AND intent = $2 \
             ORDER BY created_at DESC \
             LIMIT $3"
        )
        .bind(user_hash)
        .bind(intent)
        .bind(limit as i64)
        .fetch_all(&self.pg)
        .await
        .map_err(|e| MemoryError::ReadError(e.to_string()))?;

        let mut results = Vec::new();
        for r in rows {
            let id: uuid::Uuid = r.try_get("id").map_err(|e| MemoryError::ReadError(e.to_string()))?;
            let user_hash: String = r.try_get("user_hash").map_err(|e| MemoryError::ReadError(e.to_string()))?;
            let tenant_id: Option<String> = r.try_get("tenant_id").map_err(|e| MemoryError::ReadError(e.to_string()))?;
            let intent: String = r.try_get("intent").map_err(|e| MemoryError::ReadError(e.to_string()))?;
            let inputs: serde_json::Value = r.try_get("inputs").map_err(|e| MemoryError::ReadError(e.to_string()))?;
            let outputs: serde_json::Value = r.try_get("outputs").map_err(|e| MemoryError::ReadError(e.to_string()))?;
            let source: String = r.try_get("source").map_err(|e| MemoryError::ReadError(e.to_string()))?;
            let created_at: chrono::DateTime<chrono::Utc> = r.try_get("created_at").map_err(|e| MemoryError::ReadError(e.to_string()))?;

            results.push(DecisionRecord {
                id,
                user_hash,
                tenant_id,
                intent,
                inputs,
                outputs,
                source,
                created_at,
            });
        }
        Ok(results)
    }

    async fn append_decision(&self, record: &DecisionRecord) -> Result<(), MemoryError> {
        sqlx::query(
            "INSERT INTO decision_records (id, user_hash, tenant_id, intent, inputs, outputs, source, created_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)"
        )
        .bind(record.id)
        .bind(&record.user_hash)
        .bind(&record.tenant_id)
        .bind(&record.intent)
        .bind(&record.inputs)
        .bind(&record.outputs)
        .bind(&record.source)
        .bind(record.created_at)
        .execute(&self.pg)
        .await
        .map_err(|e| MemoryError::WriteError(e.to_string()))?;
        Ok(())
    }
}
