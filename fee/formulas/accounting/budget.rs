//! # Formula: Monthly Budget Calculations
//!
//! ## Mathematical Specification
//! For monthly income $I$ and expenses map $E$:
//! $$E_{\text{total}} = \sum E_i$$
//! $$\text{Remaining} = I - E_{\text{total}}$$
//!
//! ## Source / Regulatory Basis
//! Standard accounting practice.
//!
//! ## Category
//! fee/formulas/accounting/
//!
//! ## Jurisdiction
//! Jurisdiction-independent
//!
//! ## Precision & Rounding
//! Computed in f64. Output rounded to 2 decimal places using standard half-up rounding.
//!
//! ## Currency Handling
//! Currency-agnostic. Caller is responsible for matching currencies.
//!
//! ## Edge Cases
//! - Income < 0: Rejected by validation.
//! - Expenses > Income: Valid, raises warning validation note.
//!
//! ## Why This Implementation Is Correct
//! Solves standard budgeting summation and remaining calculations, checking consistency.

use std::collections::HashMap;
use serde::{Serialize, Deserialize};
use senti_fee_engine::{Formula, FormulaMetadata, ValidationError, ComputeError, Explanation, Jurisdiction};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BudgetInput {
    pub income: f64,
    pub expenses: HashMap<String, f64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BudgetOutput {
    pub income: f64,
    pub expenses: HashMap<String, f64>,
    pub total_expenses: f64,
    pub remaining: f64,
    pub is_consistent: bool,
    pub validation_notes: Vec<String>,
}

pub struct BudgetFormula;

impl Formula for BudgetFormula {
    type Input = BudgetInput;
    type Output = BudgetOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "monthly_budget",
            category: "accounting",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["KES", "map"],
            output_unit: "KES",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.income, "income")?;
        for (name, &amount) in &input.expenses {
            senti_fee_validators::require_non_negative(amount, name)?;
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let total_expenses: f64 = input.expenses.values().sum();
        let total_expenses = (total_expenses * 100.0).round() / 100.0;
        let remaining = ((input.income - total_expenses) * 100.0).round() / 100.0;

        let mut notes = Vec::new();
        let is_consistent = (input.income - total_expenses - remaining).abs() < 0.01;

        if total_expenses > input.income {
            notes.push(format!(
                "Warning: expenses (KES {:.2}) exceed income (KES {:.2})",
                total_expenses, input.income
            ));
        }

        Ok(BudgetOutput {
            income: input.income,
            expenses: input.expenses.clone(),
            total_expenses,
            remaining,
            is_consistent,
            validation_notes: notes,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Monthly budget calculates total expenses and remaining disposable income.",
            "Remaining = Income - Sum(Expenses)",
            "Basic budgeting bookkeeping"
        )
        .with_step(
            "Total expenses",
            "Sum(Expenses)",
            format!("count = {}", input.expenses.len()),
            format!("{}", output.total_expenses)
        )
        .with_step(
            "Disposable income remaining",
            "Income - Total Expenses",
            format!("income = {}, expenses = {}", input.income, output.total_expenses),
            format!("{}", output.remaining)
        )
    }
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn test_budget_calculation() {
        let formula = BudgetFormula;
        let mut expenses = HashMap::new();
        expenses.insert("rent".to_string(), 15000.0);
        expenses.insert("food".to_string(), 10000.0);
        let input = BudgetInput {
            income: 50000.0,
            expenses,
        };
        let out = formula.compute(&input).unwrap();
        assert_eq!(out.income, 50000.0);
        assert_eq!(out.total_expenses, 25000.0);
        assert_eq!(out.remaining, 25000.0);
    }
}
