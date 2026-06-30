#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FeeCalculation {
    pub label: String,
    pub value: f64,
    pub unit: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FeeResult {
    pub intent: String,
    pub is_complete: bool,
    pub answer: Option<String>,
    pub calculations: Vec<FeeCalculation>,
    pub formula_used: String,
    pub rate_version: u32,
}

impl FeeResult {
    pub fn needs_data(intent: &str, message: &str) -> Self {
        Self {
            intent:       intent.to_string(),
            is_complete:  false,
            answer:       Some(message.to_string()),
            calculations: Vec::new(),
            formula_used: "incomplete".to_string(),
            rate_version: 0,
        }
    }

    pub fn incomplete(intent: &str) -> Self {
        Self {
            intent:       intent.to_string(),
            is_complete:  false,
            answer:       None,
            calculations: Vec::new(),
            formula_used: "incomplete".to_string(),
            rate_version: 0,
        }
    }
}
