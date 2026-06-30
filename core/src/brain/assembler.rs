#[derive(Debug, Clone, serde::Serialize)]
pub struct StructuredResponse {
    pub fact_section:   Option<FactSection>,
    pub explanation:    Option<String>,
    pub warnings:       Vec<Warning>,
    pub confidence:     ResponseConfidence,
    pub response_type:  ResponseType,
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
            },
            response_type: ResponseType::Refusal,
        }
    }
}
