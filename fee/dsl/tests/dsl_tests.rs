// Test code - .unwrap() on a known-good fixture is standard and acceptable here.
#![allow(clippy::unwrap_used)]

use std::collections::HashMap;
use std::sync::Arc;
use senti_fee_engine::{Formula, Jurisdiction};
use senti_fee_dsl::generated::monthly_budget::{MonthlyBudgetFormula, MonthlyBudgetInput};
use senti_fee_dsl::generated::dsl_simple_interest::{DslSimpleInterestFormula, DslSimpleInterestInput};
use senti_fee_dsl::parser::parse_str;
use senti_fee_dsl::verifier::StaticVerifier;

#[test]
fn test_parser_and_verifier_success() {
    let yaml = r#"
id: test_formula
category: test
jurisdiction: Global
version: 1.2.3
effective_date: "2025-12-26"
deterministic: true
input_units:
  - USD
  - percentage
output_unit: USD
doc:
  summary: "A test formula"
  mathematical_specification: "y = x * r"
  regulatory_basis: "Internal testing"
  precision_rounding: "none"
  currency_handling: "USD"
  edge_cases: []
  why_correct: "Simple test case"
inputs:
  amount:
    type: f64
    unit: USD
    validators:
      - non_negative
  rate:
    type: f64
    unit: percentage
    validators:
      - rule: range
        min: 0.0
        max: 100.0
outputs:
  - name: amount
    type: f64
    expr: "input.amount"
  - name: result
    type: f64
    expr: "input.amount * (input.rate / 100.0)"
explanation:
  description: "Test description"
  formula: "Result = Amount * Rate"
  basis: "Test basis"
  steps: []
"#;

    let parsed = parse_str(yaml).expect("Failed to parse valid YAML");
    assert_eq!(parsed.id, "test_formula");
    assert_eq!(parsed.category, "test");
    assert_eq!(parsed.version, "1.2.3");
    
    StaticVerifier::verify(&parsed).expect("Static validation failed for a valid formula");
}

#[test]
fn test_verifier_failures() {
    // 1. Invalid version
    let yaml_bad_version = r#"
id: test_formula
category: test
jurisdiction: Global
version: invalid-version
effective_date: null
deterministic: true
input_units: [USD]
output_unit: USD
doc:
  summary: "A test formula"
  mathematical_specification: "y = x"
  regulatory_basis: "Internal testing"
  precision_rounding: "none"
  currency_handling: "USD"
  edge_cases: []
  why_correct: "Simple test case"
inputs: {}
outputs:
  - name: res
    type: f64
    expr: "0.0"
explanation:
  description: "Test description"
  formula: "Result"
  basis: "Test basis"
  steps: []
"#;
    let parsed = parse_str(yaml_bad_version).unwrap();
    assert!(StaticVerifier::verify(&parsed).is_err());

    // 2. Unregistered unit
    let yaml_bad_unit = r#"
id: test_formula
category: test
jurisdiction: Global
version: 1.0.0
effective_date: null
deterministic: true
input_units: [USD]
output_unit: USD
doc:
  summary: "A test"
  mathematical_specification: "y"
  regulatory_basis: "Test"
  precision_rounding: "none"
  currency_handling: "USD"
  edge_cases: []
  why_correct: "Test"
inputs:
  val:
    type: f64
    unit: KES # KES not in input_units
    validators: []
outputs:
  - name: res
    type: f64
    expr: "0.0"
explanation:
  description: "Test description"
  formula: "Result"
  basis: "Test basis"
  steps: []
"#;
    let parsed = parse_str(yaml_bad_unit).unwrap();
    assert!(StaticVerifier::verify(&parsed).is_err());

    // 3. Dependency cycle / Ordering violation
    let yaml_cycle = r#"
id: test_formula
category: test
jurisdiction: Global
version: 1.0.0
effective_date: null
deterministic: true
input_units: [USD]
output_unit: USD
doc:
  summary: "A test"
  mathematical_specification: "y"
  regulatory_basis: "Test"
  precision_rounding: "none"
  currency_handling: "USD"
  edge_cases: []
  why_correct: "Test"
inputs: {}
outputs:
  - name: a
    type: f64
    expr: "b + 1.0"
  - name: b
    type: f64
    expr: "2.0"
explanation:
  description: "Test description"
  formula: "Result"
  basis: "Test basis"
  steps: []
"#;
    let parsed = parse_str(yaml_cycle).unwrap();
    let res = StaticVerifier::verify(&parsed);
    assert!(res.is_err());
    let err_msg = res.unwrap_err().to_string();
    assert!(err_msg.contains("Ordering violation") || err_msg.contains("references 'b'"));
}

#[test]
fn test_compiled_monthly_budget() {
    let formula = MonthlyBudgetFormula;
    
    // Test metadata
    let meta = formula.metadata();
    assert_eq!(meta.id, "monthly_budget");
    assert_eq!(meta.category, "accounting");
    assert_eq!(meta.jurisdiction, Jurisdiction::Global);
    assert_eq!(meta.version, "1.0.0");
    assert_eq!(meta.output_unit, "KES");
    
    // Test validation
    let mut expenses = HashMap::new();
    expenses.insert("rent".to_string(), 20000.0);
    expenses.insert("utilities".to_string(), 5000.0);
    
    let valid_input = MonthlyBudgetInput {
        income: 50000.0,
        expenses: expenses.clone(),
    };
    assert!(formula.validate(&valid_input).is_ok());

    let invalid_input = MonthlyBudgetInput {
        income: -100.0,
        expenses: expenses.clone(),
    };
    assert!(formula.validate(&invalid_input).is_err());

    let mut bad_expenses = expenses.clone();
    bad_expenses.insert("bad".to_string(), -50.0);
    let invalid_expense_input = MonthlyBudgetInput {
        income: 50000.0,
        expenses: bad_expenses,
    };
    assert!(formula.validate(&invalid_expense_input).is_err());

    // Test computation
    let out = formula.compute(&valid_input).expect("Calculation failed");
    assert_eq!(out.income, 50000.0);
    assert_eq!(out.total_expenses, 25000.0);
    assert_eq!(out.remaining, 25000.0);
    assert!(out.is_consistent);
    assert!(out.validation_notes.is_empty());

    // Test compute warning (expenses > income)
    let mut high_expenses = HashMap::new();
    high_expenses.insert("rent".to_string(), 60000.0);
    let overbudget_input = MonthlyBudgetInput {
        income: 50000.0,
        expenses: high_expenses,
    };
    let out_over = formula.compute(&overbudget_input).unwrap();
    assert_eq!(out_over.total_expenses, 60000.0);
    assert_eq!(out_over.remaining, -10000.0);
    assert!(!out_over.validation_notes.is_empty());
    assert!(out_over.validation_notes[0].contains("Warning: expenses"));

    // Test explanation
    let explanation = formula.explain(&valid_input, &out);
    assert_eq!(explanation.summary, "Monthly budget calculates total expenses and remaining disposable income.");
    assert_eq!(explanation.mathematical_basis, "Remaining = Income - Sum(Expenses)");
    assert_eq!(explanation.steps.len(), 2);
    assert_eq!(explanation.steps[0].label, "Total expenses");
    assert_eq!(explanation.steps[0].result, "25000");
}

#[test]
fn test_compiled_simple_interest() {
    let formula = DslSimpleInterestFormula;
    
    // Test metadata
    let meta = formula.metadata();
    assert_eq!(meta.id, "dsl_simple_interest");
    assert_eq!(meta.category, "banking");
    assert_eq!(meta.jurisdiction, Jurisdiction::Global);
    assert_eq!(meta.version, "1.0.0");
    assert_eq!(meta.output_unit, "KES");
    
    // Test validation
    let valid_input = DslSimpleInterestInput {
        principal: 10000.0,
        rate: 5.0,
        time: 2.0,
    };
    assert!(formula.validate(&valid_input).is_ok());

    let invalid_input = DslSimpleInterestInput {
        principal: -10000.0,
        rate: 5.0,
        time: 2.0,
    };
    assert!(formula.validate(&invalid_input).is_err());

    // Test computation
    let out = formula.compute(&valid_input).unwrap();
    assert_eq!(out.principal, 10000.0);
    assert_eq!(out.rate, 5.0);
    assert_eq!(out.time, 2.0);
    assert_eq!(out.interest, 1000.0);
    assert_eq!(out.total_payable, 11000.0);
}

#[test]
fn test_registration_and_anyformula() {
    let formula = Arc::new(MonthlyBudgetFormula);
    senti_fee_registry::register(formula.clone());

    let registered = senti_fee_registry::get("monthly_budget").expect("Failed to get formula from registry");
    assert_eq!(registered.metadata().id, "monthly_budget");

    // Test json execution via AnyFormula
    let input_json = serde_json::json!({
        "income": 100000.0,
        "expenses": {
            "food": 12000.0,
            "transport": 8000.0
        }
    });

    let out_json = registered.compute_json(&input_json).expect("compute_json failed");
    assert_eq!(out_json["total_expenses"], 20000.0);
    assert_eq!(out_json["remaining"], 80000.0);
}
