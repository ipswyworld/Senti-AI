use uuid::Uuid;
use chrono::{DateTime, Utc};
use fee::types::FeeResult;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ProvenanceTrace {
    pub request_id: Uuid,
    pub events:     Vec<ProvenanceEvent>,
    pub started_at: DateTime<Utc>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum ProvenanceEvent {
    MetaStateLoaded {
        policy_version: u32,
        fee_rate_version: u32,
        mode: String,
        timestamp: DateTime<Utc>,
    },
    SafetyChecked {
        passed: bool,
        rule_id: Option<String>,
        timestamp: DateTime<Utc>,
    },
    RequestClassified {
        class: String,
        timestamp: DateTime<Utc>,
    },
    IntentClassified {
        method: String,
        intent: String,
        confidence: f32,
        timestamp: DateTime<Utc>,
    },
    MemoryRead {
        tier: String,
        domain: Option<String>,
        hits: usize,
        duration_ms: u64,
        timestamp: DateTime<Utc>,
    },
    FeeExecuted {
        formula: String,
        rate_version: u32,
        duration_ms: u64,
        timestamp: DateTime<Utc>,
    },
    CapabilityCalled {
        cap_id: String,
        version: String,
        duration_ms: u64,
        success: bool,
        timestamp: DateTime<Utc>,
    },
    TruthOverride {
        source_a:       String,
        source_b:       String,
        overridden:     String,
        final_value:    String,
        rule_id:        String,
        timestamp:      DateTime<Utc>,
    },
    MlValidationFailed {
        worker:  String,
        field:   String,
        reason:  String,
        timestamp: DateTime<Utc>,
    },
    MemoryWritten {
        tier:       String,
        source:     String,
        fact_count: usize,
        timestamp:  DateTime<Utc>,
    },
    ResponseBuilt {
        response_type: String,
        has_fee:       bool,
        has_narration: bool,
        timestamp:     DateTime<Utc>,
    },
}

impl ProvenanceTrace {
    pub fn new(request_id: Uuid) -> Self {
        Self {
            request_id,
            events: Vec::new(),
            started_at: senti_chronos::Chronos.utc_now(),
        }
    }

    pub fn push(&mut self, event: ProvenanceEvent) {
        self.events.push(event);
    }

    pub fn elapsed_ms(&self) -> u64 {
        let diff = senti_chronos::Chronos.utc_now().signed_duration_since(self.started_at);
        diff.num_milliseconds().max(0) as u64
    }
}
