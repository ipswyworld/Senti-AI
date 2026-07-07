use rayon::prelude::*;
use serde_json::Value;

pub struct ParallelBatchJob {
    pub formula_id: String,
    pub input: Value,
}

pub struct ParallelBatchResult {
    pub formula_id: String,
    pub result: Result<Value, String>,
}

pub fn execute_batch(jobs: Vec<ParallelBatchJob>) -> Vec<ParallelBatchResult> {
    jobs.into_par_iter()
        .map(|job| {
            let res = match senti_fee_registry::get(&job.formula_id) {
                Some(formula) => {
                    if let Err(e) = formula.validate_json(&job.input) {
                        Err(format!("Validation failed: {}", e))
                    } else {
                        match formula.compute_json(&job.input) {
                            Ok(out) => Ok(out),
                            Err(e) => Err(format!("Computation failed: {}", e)),
                        }
                    }
                }
                None => Err(format!("Formula '{}' not found in registry", job.formula_id)),
            };

            ParallelBatchResult {
                formula_id: job.formula_id,
                result: res,
            }
        })
        .collect()
}
