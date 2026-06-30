use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use uuid::Uuid;

// ── QUERY EVENT ─────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryEvent {
    pub event_id:        Uuid,
    pub timestamp:       DateTime<Utc>,
    pub request_id:      Uuid,
    pub user_hash:       String,
    pub tenant_id:       Option<String>,
    pub mode:            String,
    pub query_preview:   String,    // First 100 chars only — no full PII
    pub intent:          String,
    pub language:        String,
    pub request_class:   String,
    pub fee_triggered:   bool,
    pub fee_formula:     Option<String>,
    pub latency_ms:      u64,
    pub response_type:   String,
}

// ── FEE EXECUTION EVENT ─────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeeExecutionEvent {
    pub event_id:     Uuid,
    pub timestamp:    DateTime<Utc>,
    pub request_id:   Uuid,
    pub user_hash:    String,
    pub formula:      String,
    pub rate_version: u32,
    pub input_hash:   String,    // Hash of inputs — not raw amounts (PII)
    pub output_hash:  String,    // Hash of outputs — not raw amounts
    pub complete:     bool,
    pub latency_us:   u64,       // Microseconds — FEE is fast
}

// ── SAFETY EVENT ─────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SafetyEvent {
    pub event_id:    Uuid,
    pub timestamp:   DateTime<Utc>,
    pub request_id:  Uuid,
    pub user_hash:   String,
    pub tenant_id:   Option<String>,
    pub event_type:  SafetyEventType,
    pub rule_id:     Option<String>,
    pub language:    String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SafetyEventType {
    Refused,
    Distress,
    Jailbreak,
    PromptInjection,
    Safe,
}

// ── AUTH EVENT ───────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthEvent {
    pub event_id:   Uuid,
    pub timestamp:  DateTime<Utc>,
    pub user_hash:  String,
    pub event_type: AuthEventType,
    pub tier:       String,
    pub success:    bool,
    pub ip_hash:    Option<String>,   // Hashed IP — never raw
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AuthEventType {
    Register,
    Login,
    Logout,
    TokenRevoked,
    StepUpGranted,
    StepUpFailed,
    PasskeyRegistered,
    PasskeyAuth,
    RateLimitHit,
}

// ── NOTIFICATION EVENT ───────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationEvent {
    pub event_id:   Uuid,
    pub timestamp:  DateTime<Utc>,
    pub user_hash:  String,
    pub channel:    NotificationChannel,
    pub event_type: String,
    pub title:      String,
    pub body:       String,
    pub metadata:   serde_json::Value,
    pub priority:   NotificationPriority,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum NotificationChannel {
    Push,
    Email,
    SMS,
    InApp,
    Telegram,
    WhatsApp,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum NotificationPriority {
    Critical,   // Safety/compliance breach
    High,       // Approval needed, rate change
    Normal,     // Reminder, digest
    Low,        // Marketing
}

// ── ML FEEDBACK EVENT ────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MLFeedbackEvent {
    pub event_id:       Uuid,
    pub timestamp:      DateTime<Utc>,
    pub request_id:     Uuid,
    pub user_hash:      String,
    pub feedback_type:  FeedbackType,
    pub intent:         String,
    pub score:          i8,          // -1, 0, +1
    pub correction:     Option<String>,
    pub domain:         String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FeedbackType {
    ThumbsUp,
    ThumbsDown,
    Correction,
    FlaggedSafety,
    FlaggedAccuracy,
}

// ── RATES UPDATE EVENT ───────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RatesUpdateEvent {
    pub event_id:    Uuid,
    pub timestamp:   DateTime<Utc>,
    pub source:      String,         // "cbk", "exchangerate_api", "duckduckgo"
    pub base:        String,         // "KES"
    pub rates:       Vec<RateEntry>,
    pub rate_type:   RateType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RateEntry {
    pub currency: String,
    pub rate:     f64,
    pub change:   Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RateType {
    Spot,
    CBKMidRate,
    CBKBuyRate,
    CBKSellRate,
    Historical { date: String },
}

// ── SEARCH EVENT ──────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchEvent {
    pub event_id:     Uuid,
    pub timestamp:    DateTime<Utc>,
    pub request_id:   Uuid,
    pub user_hash:    String,
    pub query:        String,
    pub results_count:usize,
    pub latency_ms:   u64,
    pub triggered_by: String,   // "user" | "system" | "rates"
}
