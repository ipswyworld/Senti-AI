#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ConfidenceState {
    pub facts: Vec<ConfidenceFact>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ConfidenceFact {
    pub fact_key:         String,
    pub value:            serde_json::Value,
    pub source_kind:      SourceKind,
    pub source_id:        String,
    pub confidence_level: ConfidenceLevel,
    pub freshness_secs:   u64,
    pub validation:       ValidationStatus,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum SourceKind {
    Fee,       // deterministic, highest trust
    Memory,    // validated stored fact
    Ml,        // schema-validated ML output
    System,    // platform config
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum ConfidenceLevel {
    Known,     // from FEE — exact
    Inferred,  // from memory — past query
    Uncertain, // from LLM — interpretation
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum ValidationStatus {
    Verified,
    Unverified,
    Rejected,
}

impl ConfidenceState {
    pub fn empty() -> Self {
        Self { facts: Vec::new() }
    }

    pub fn add_fee_fact(&mut self, key: &str, value: serde_json::Value) {
        self.facts.push(ConfidenceFact {
            fact_key:         key.to_string(),
            value,
            source_kind:      SourceKind::Fee,
            source_id:        "fee_engine".to_string(),
            confidence_level: ConfidenceLevel::Known,
            freshness_secs:   0,
            validation:       ValidationStatus::Verified,
        });
    }
}
