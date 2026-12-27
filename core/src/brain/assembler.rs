#[derive(Debug, Clone, serde::Serialize)]
pub struct StructuredResponse {
    pub fact_section:   Option<FactSection>,
    pub explanation:    Option<String>,
    pub warnings:       Vec<Warning>,
    pub confidence:     ResponseConfidence,
    pub response_type:  ResponseType,
    /// Structured UI blocks (table/chart/metric/form/spreadsheet/
    /// file_artifact) matching the `UIBlock` union already defined in
    /// ui/web/types.ts and ui/mobile/types.ts. Empty on every existing
    /// response path unless a caller explicitly populates it (see the
    /// FEE branch in pipeline.rs, which turns real calculation output
    /// into a `table` block) - this is additive, nothing that produced
    /// a response before this field existed needs to change behavior.
    #[serde(default)]
    pub blocks: Vec<serde_json::Value>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct FactSection {
    pub summary:      String,
    pub calculations: Vec<Calculation>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct Calculation {
    pub label:  String,
    pub value:  String,
    pub note:   Option<String>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct Warning {
    pub severity: WarningSeverity,
    pub message:  String,
    pub rule_ref: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub enum WarningSeverity {
    Info,
    Warning,
    Breach,
    Refusal,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct ResponseConfidence {
    pub overall:  String,  // "exact" | "high" | "moderate" | "low"
    pub fee_used: bool,
    pub sources:  Vec<String>,
    /// The model that wrote the wording, as its worker reported it; None when no model was involved.
    pub model_version: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub enum ResponseType {
    FactOnly,
    FactWithNarration,
    AdvisoryWithFact,
    Conversational,
    Refusal,
}

impl StructuredResponse {
    /// Track 2 [Backend] #52: Trust & Explainability - direct wiring of
    /// explainability::assess() onto the type it was always meant to
    /// analyze. Confirmed by grep before writing this: nothing called
    /// explainability::assess/assess_response anywhere in the repo
    /// before this method existed - the heuristic was real and tested
    /// but genuinely unreachable. Any caller holding a StructuredResponse
    /// (or a brain::pipeline::PipelineResult, which wraps one) can now
    /// get its trust assessment with one call.
    pub fn trust_assessment(&self) -> crate::brain::explainability::TrustAssessment {
        crate::brain::explainability::assess(&self.confidence)
    }

    pub fn refusal(message: String) -> Self {
        Self {
            fact_section: None,
            explanation:  Some(message),
            warnings:     vec![Warning {
                severity: WarningSeverity::Refusal,
                message:  "Request refused by policy".to_string(),
                rule_ref: None,
            }],
            confidence:   ResponseConfidence {
                overall:  "exact".to_string(),
                fee_used: false,
                sources:  vec!["safety_interceptor".to_string()],
                model_version: None,
            },
            response_type: ResponseType::Refusal,
            blocks: Vec::new(),
        }
    }
}
