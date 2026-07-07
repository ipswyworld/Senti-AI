use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExplanationStep {
    pub label: String,
    pub formula: String,
    pub values: String,
    pub result: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Explanation {
    pub summary: String,
    pub mathematical_basis: String,
    pub citation: String,
    pub steps: Vec<ExplanationStep>,
}

impl Explanation {
    pub fn new(summary: impl Into<String>, basis: impl Into<String>, citation: impl Into<String>) -> Self {
        Self {
            summary: summary.into(),
            mathematical_basis: basis.into(),
            citation: citation.into(),
            steps: Vec::new(),
        }
    }

    pub fn with_step(mut self, label: impl Into<String>, formula: impl Into<String>, values: impl Into<String>, result: impl Into<String>) -> Self {
        self.steps.push(ExplanationStep {
            label: label.into(),
            formula: formula.into(),
            values: values.into(),
            result: result.into(),
        });
        self
    }
}
