use std::collections::HashMap;
use std::fs;
use std::path::Path;
use serde::{Deserialize, Serialize};
use anyhow::{Context, Result};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DslFormula {
    pub id: String,
    pub category: String,
    pub jurisdiction: String,
    pub version: String,
    pub effective_date: Option<String>,
    pub deterministic: bool,
    pub input_units: Vec<String>,
    pub output_unit: String,
    #[serde(default)]
    pub requires: Vec<String>,
    pub struct_prefix: Option<String>,
    pub doc: DslDoc,
    pub inputs: HashMap<String, DslInput>,
    #[serde(default)]
    pub custom_validation: Vec<String>,
    pub outputs: Vec<DslOutput>,
    pub explanation: DslExplanation,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DslDoc {
    pub summary: String,
    pub mathematical_specification: String,
    pub regulatory_basis: String,
    pub precision_rounding: String,
    pub currency_handling: String,
    pub edge_cases: Vec<String>,
    pub why_correct: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DslInput {
    pub r#type: String,
    pub unit: String,
    #[serde(default)]
    pub validators: Vec<DslValidator>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum DslValidator {
    Simple(String),
    Parameterized(ParameterizedValidator),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "rule", rename_all = "snake_case")]
pub enum ParameterizedValidator {
    Range { min: f64, max: f64 },
    Custom { code: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DslOutput {
    pub name: String,
    pub r#type: String,
    pub expr: String,
    pub round: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DslExplanation {
    pub description: String,
    pub formula: String,
    pub basis: String,
    pub steps: Vec<DslExplanationStep>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DslExplanationStep {
    pub name: String,
    pub formula: String,
    pub value_expr: String,
    pub info_expr: String,
}

pub fn parse_file<P: AsRef<Path>>(path: P) -> Result<DslFormula> {
    let p = path.as_ref();
    let content = fs::read_to_string(p)
        .with_context(|| format!("Failed to read DSL file: {:?}", p))?;
    parse_str(&content)
}

pub fn parse_str(content: &str) -> Result<DslFormula> {
    serde_yaml::from_str(content).context("Failed to deserialize DSL YAML")
}
