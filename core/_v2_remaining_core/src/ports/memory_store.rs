use async_trait::async_trait;
use uuid::Uuid;
use crate::error::MemoryError;
use crate::self_model::meta_state::UserTier;

/// Session data stored in Redis (Tier 1)
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SessionData {
    pub user_hash:   String,
    pub thread_id:   Option<Uuid>,
    pub recent_msgs: Vec<SessionMessage>,
    pub task_state:  Option<String>,
    pub created_at:  chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SessionMessage {
    pub role:      String,
    pub content:   String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

/// Structured user profile stored in Postgres (Tier 2)
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, Default)]
pub struct UserProfile {
    pub user_hash:           String,
    pub monthly_income_kes:  Option<f64>,
    pub employment_type:     Option<String>,
    pub language_preference: Option<String>,
    pub risk_tolerance:      Option<String>,
    pub primary_goal:        Option<String>,
    pub domain_facts:        std::collections::HashMap<String, serde_json::Value>,
    pub updated_at:          Option<chrono::DateTime<chrono::Utc>>,
}

/// Validated facts to write to profile
#[derive(Debug, Clone)]
pub struct ValidatedFacts {
    pub source:     WriteSource,
    pub facts:      std::collections::HashMap<String, serde_json::Value>,
    pub confidence: f32,
}

#[derive(Debug, Clone)]
pub enum WriteSource {
    FeeOutput,
    ValidatedRlm { schema_version: String },
    Whitelisted   { pattern_id: String },
}

/// Decision record stored in Postgres (Tier 3, append-only)
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DecisionRecord {
    pub id:           Uuid,
    pub user_hash:    String,
    pub tenant_id:    Option<String>,
    pub intent:       String,
    pub inputs:       serde_json::Value,
    pub outputs:      serde_json::Value,
    pub source:       String,
    pub created_at:   chrono::DateTime<chrono::Utc>,
}

/// Semantic memory retrieved from Qdrant (Tier 4)
#[derive(Debug, Clone)]
pub struct SemanticMemory {
    pub query:      String,
    pub response:   String,
    pub intent:     String,
    pub score:      f32,
    pub timestamp:  chrono::DateTime<chrono::Utc>,
}

#[async_trait]
pub trait MemoryStore: Send + Sync {
    // Tier 1 — Session (Redis)
    async fn read_session(&self, user_hash: &str)
        -> Result<Option<SessionData>, MemoryError>;
    async fn write_session(&self, user_hash: &str, data: &SessionData)
        -> Result<(), MemoryError>;

    // Tier 2 — Profile (Postgres)
    async fn read_profile(&self, user_hash: &str)
        -> Result<Option<UserProfile>, MemoryError>;
    async fn write_profile(&self, user_hash: &str, facts: &ValidatedFacts)
        -> Result<(), MemoryError>;

    // Tier 3 — Decision (Postgres, append-only)
    async fn read_decisions(
        &self,
        user_hash: &str,
        intent:    &str,
        limit:     usize,
    ) -> Result<Vec<DecisionRecord>, MemoryError>;
    async fn append_decision(&self, record: &DecisionRecord)
        -> Result<(), MemoryError>;
}
