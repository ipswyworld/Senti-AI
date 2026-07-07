use std::time::Instant;
use serde_json::Value;
use senti_fee_engine::AnyFormula;

pub struct BenchmarkResult {
    pub elapsed_nanos: u64,
    pub result: Result<Value, String>,
}

pub fn benchmark_formula(formula: &dyn AnyFormula, input: &Value, iterations: usize) -> BenchmarkResult {
    let _ = formula.compute_json(input);

    let start = Instant::now();
    let mut last_res = Ok(Value::Null);

    for _ in 0..iterations {
        last_res = formula.compute_json(input).map_err(|e| e.to_string());
    }

    let elapsed = start.elapsed();
    let elapsed_nanos = elapsed.as_nanos() as u64 / iterations as u64;

    BenchmarkResult {
        elapsed_nanos,
        result: last_res,
    }
}
