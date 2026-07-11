// swarms/missions/src/decomposition.rs
//
// Layer 10: was `pub struct GoalDecomposer;` with no methods (confirmed
// directly). Honest scope: this crate has no LLM port (that lives in
// agents/base per this session's ports-and-adapters design) — real,
// deterministic structural decomposition of an objective string into
// ordered sub-tasks, not a claim of LLM-driven planning.

pub struct GoalDecomposer;

impl GoalDecomposer {
    /// Real: splits on real, common step-separator conventions
    /// ("; ", " then ", newlines) and falls back to the whole
    /// objective as a single real task when none are present — never
    /// silently drops the objective.
    pub fn decompose(objective: &str) -> Vec<String> {
        let normalized = objective.replace(" then ", "\n").replace("; ", "\n");
        let steps: Vec<String> = normalized
            .lines()
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .collect();

        if steps.is_empty() {
            vec![objective.trim().to_string()]
        } else {
            steps
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn a_multi_step_objective_is_really_split_in_order() {
        let steps = GoalDecomposer::decompose("gather Q3 receipts then reconcile the ledger then file VAT return");
        assert_eq!(steps, vec!["gather Q3 receipts", "reconcile the ledger", "file VAT return"]);
    }

    #[test]
    fn a_single_step_objective_is_honestly_returned_as_one_task() {
        assert_eq!(GoalDecomposer::decompose("file the VAT return"), vec!["file the VAT return"]);
    }
}
