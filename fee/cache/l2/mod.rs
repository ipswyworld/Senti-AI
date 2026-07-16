use serde_json::Value;
use senti_fee_engine::{AnyFormula, ComputeError};

/// Generates a stable cache key based on the formula ID, version, and input value.
pub fn generate_key(formula_id: &str, version: &str, input: &Value) -> String {
    let input_str = serde_json::to_string(input).unwrap_or_else(|_| "{}".to_string());
    format!("l2:{}:{}:{}", formula_id, version, input_str)
}

/// Retrieves a cached formula output from the L2 cache.
pub fn get(formula_id: &str, version: &str, input: &Value) -> Option<Value> {
    let key = generate_key(formula_id, version, input);
    crate::l2_get(&key)
}

/// Sets a formula output in the L2 cache.
pub fn set(formula_id: &str, version: &str, input: &Value, output: Value) {
    let key = generate_key(formula_id, version, input);
    crate::l2_set(&key, output);
}

/// Helper that wraps formula execution with L2 caching.
/// If the output is cached, it is returned. Otherwise, it is computed, cached, and returned.
pub fn get_or_compute<F>(formula: &F, input: &Value) -> Result<Value, ComputeError>
where
    F: AnyFormula + ?Sized,
{
    let metadata = formula.metadata();
    if let Some(cached) = get(metadata.id, metadata.version, input) {
        return Ok(cached);
    }
    let output = formula.compute_json(input)?;
    set(metadata.id, metadata.version, input, output.clone());
    Ok(output)
}

/// Helper that retrieves a cached value or computes it using a lazy computation function.
pub fn get_or_compute_lazy<F>(
    formula_id: &str,
    version: &str,
    input: &Value,
    compute_fn: F,
) -> Result<Value, ComputeError>
where
    F: FnOnce() -> Result<Value, ComputeError>,
{
    if let Some(cached) = get(formula_id, version, input) {
        return Ok(cached);
    }
    let output = compute_fn()?;
    set(formula_id, version, input, output.clone());
    Ok(output)
}

/// Invalidates/removes a formula output from the L2 cache by overwriting with Null.
pub fn invalidate(formula_id: &str, version: &str, input: &Value) {
    let key = generate_key(formula_id, version, input);
    crate::l2_set(&key, Value::Null);
}
