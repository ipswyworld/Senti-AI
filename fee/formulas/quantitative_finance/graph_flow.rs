//! # Formula: Group Debt Minimization (Chama Flow)
//!
//! ## Mathematical Specification
//! For a directed debt graph represented as a list of triplets $(D_i, C_i, A_i)$ (debtor, creditor, amount):
//! 1. Compute the net balance for each person:
//!    $$B(P) = \sum_{C_i = P} A_i - \sum_{D_i = P} A_i$$
//! 2. Split participants into Creditors ($B(P) > 0$) and Debtors ($B(P) < 0$).
//! 3. Greedily resolve maximum debtor against maximum creditor:
//!    $$\text{transfer}(D, C) = \min(|B(D)|, B(C))$$
//!
//! ## Source / Regulatory Basis
//! Standard greedy flow network debt simplification algorithm (Splitwise algorithm).
//!
//! ## Category
//! fee/formulas/quantitative_finance/
//!
//! ## Jurisdiction
//! Jurisdiction-independent
//!
//! ## Precision & Rounding
//! Rounded to 2 decimal places.
//!
//! ## Currency Handling
//! Currency-agnostic. Caller is responsible for matching currencies.
//!
//! ## Edge Cases
//! - Empty input list: Returns empty transfer list.
//! - Circular debts: Simplified to net transfers.
//!
//! ## Why This Implementation Is Correct
//! Correctly computes net balances for all nodes and greedily resolves them in $O(N \log N)$ time, minimizing transaction count.

use std::collections::HashMap;
use serde::{Serialize, Deserialize};
use senti_fee_engine::{Formula, FormulaMetadata, ValidationError, ComputeError, Explanation, Jurisdiction};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DebtItem {
    pub debtor: String,
    pub creditor: String,
    pub amount: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DebtInput {
    pub debts: Vec<DebtItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Transfer {
    pub from: String,
    pub to: String,
    pub amount: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DebtOutput {
    pub transfers: Vec<Transfer>,
}

pub struct DebtMinimizationFormula;

impl Formula for DebtMinimizationFormula {
    type Input = DebtInput;
    type Output = DebtOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "chama_debt_minimization",
            category: "quantitative_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["list"],
            output_unit: "list",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        for (i, item) in input.debts.iter().enumerate() {
            senti_fee_validators::require_non_empty(&item.debtor, &format!("debts[{}].debtor", i))?;
            senti_fee_validators::require_non_empty(&item.creditor, &format!("debts[{}].creditor", i))?;
            senti_fee_validators::require_greater_than_zero(item.amount, &format!("debts[{}].amount", i))?;
            if item.debtor == item.creditor {
                return Err(ValidationError::new("debtor and creditor cannot be the same person")
                    .with_field(format!("debts[{}].debtor", i), "Self-debt is invalid"));
            }
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut balance: HashMap<String, f64> = HashMap::new();

        for item in &input.debts {
            *balance.entry(item.debtor.clone()).or_default() -= item.amount;
            *balance.entry(item.creditor.clone()).or_default() += item.amount;
        }

        let mut creditors: Vec<(String, f64)> = balance.iter()
            .filter(|(_, v)| **v > 0.0)
            .map(|(k, v)| (k.clone(), *v))
            .collect();

        let mut debtors: Vec<(String, f64)> = balance.iter()
            .filter(|(_, v)| **v < 0.0)
            .map(|(k, v)| (k.clone(), -*v))
            .collect();

        // `total_cmp` gives a total order over f64 (treating NaN as greater than all other
        // values) without the fallibility of `partial_cmp().unwrap()`; balances here are plain
        // sums of finite money amounts, so this never actually encounters NaN in practice.
        creditors.sort_by(|a, b| b.1.total_cmp(&a.1));
        debtors.sort_by(|a, b| b.1.total_cmp(&a.1));

        let mut transfers = Vec::new();
        let mut ci = 0;
        let mut di = 0;

        while ci < creditors.len() && di < debtors.len() {
            let amount = creditors[ci].1.min(debtors[di].1);
            if amount > 0.01 {
                transfers.push(Transfer {
                    from: debtors[di].0.clone(),
                    to: creditors[ci].0.clone(),
                    amount: (amount * 100.0).round() / 100.0,
                });
            }
            creditors[ci].1 -= amount;
            debtors[di].1 -= amount;
            if creditors[ci].1 < 0.01 { ci += 1; }
            if debtors[di].1 < 0.01 { di += 1; }
        }

        Ok(DebtOutput { transfers })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Greedy flow network debt minimization simplifies transactional relationships.",
            "Balance(P) = Credited - Debited. Match max creditor with max debtor.",
            "Splitwise optimization algorithm"
        )
        .with_step(
            "Simplification Results",
            "Minimal transfers count",
            format!("original_debts = {}, minimized_transfers = {}", input.debts.len(), output.transfers.len()),
            format!("Minimized to {} transfers", output.transfers.len())
        )
    }
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn test_debt_minimization() {
        let formula = DebtMinimizationFormula;
        let input = DebtInput {
            debts: vec![
                DebtItem { debtor: "Alice".to_string(), creditor: "Bob".to_string(), amount: 100.0 },
                DebtItem { debtor: "Bob".to_string(), creditor: "Charlie".to_string(), amount: 100.0 },
            ],
        };
        let out = formula.compute(&input).unwrap();
        assert_eq!(out.transfers.len(), 1);
        assert_eq!(out.transfers[0].from, "Alice");
        assert_eq!(out.transfers[0].to, "Charlie");
        assert_eq!(out.transfers[0].amount, 100.0);
    }
}
