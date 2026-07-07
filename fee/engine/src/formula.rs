use serde_json::Value;
use chrono::NaiveDate;
use crate::{ValidationError, ComputeError, Explanation, Jurisdiction};

pub struct FormulaMetadata {
    pub id: &'static str,
    pub category: &'static str,
    pub jurisdiction: Jurisdiction,
    pub version: &'static str,
    pub effective_date: Option<NaiveDate>,
    pub deterministic: bool,
    pub input_units: &'static [&'static str],
    pub output_unit: &'static str,
    pub requires: &'static [&'static str],
}

pub trait Formula {
    type Input;
    type Output;

    fn metadata(&self) -> FormulaMetadata;
    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError>;
    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError>;
    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation;
}

pub trait AnyFormula: Send + Sync {
    fn metadata(&self) -> FormulaMetadata;
    fn validate_json(&self, input: &Value) -> Result<(), ValidationError>;
    fn compute_json(&self, input: &Value) -> Result<Value, ComputeError>;
    fn explain_json(&self, input: &Value, output: &Value) -> Explanation;
}

impl<T, I, O> AnyFormula for T
where
    T: Formula<Input = I, Output = O> + Send + Sync,
    I: serde::de::DeserializeOwned + serde::Serialize,
    O: serde::Serialize + serde::de::DeserializeOwned,
{
    fn metadata(&self) -> FormulaMetadata {
        Formula::metadata(self)
    }

    fn validate_json(&self, input: &Value) -> Result<(), ValidationError> {
        let parsed: I = serde_json::from_value(input.clone())
            .map_err(|e| ValidationError::new(format!("Input deserialization error: {}", e)))?;
        Formula::validate(self, &parsed)
    }

    fn compute_json(&self, input: &Value) -> Result<Value, ComputeError> {
        let parsed: I = serde_json::from_value(input.clone())
            .map_err(|e| ComputeError::Internal(format!("Input deserialization error: {}", e)))?;
        let output = Formula::compute(self, &parsed)?;
        serde_json::to_value(output)
            .map_err(|e| ComputeError::Internal(format!("Output serialization error: {}", e)))
    }

    fn explain_json(&self, input: &Value, output: &Value) -> Explanation {
        let parsed_in: I = match serde_json::from_value(input.clone()) {
            Ok(v) => v,
            Err(e) => return Explanation::new("Error", "Deserialization error", e.to_string()),
        };
        let parsed_out: O = match serde_json::from_value(output.clone()) {
            Ok(v) => v,
            Err(e) => return Explanation::new("Error", "Deserialization error", e.to_string()),
        };
        Formula::explain(self, &parsed_in, &parsed_out)
    }
}
