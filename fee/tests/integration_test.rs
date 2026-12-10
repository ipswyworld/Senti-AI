// Test code - .unwrap()/panic!() on a known-good fixture, or panicking with a
// descriptive message on a test assertion failure, is standard and acceptable here.
#![allow(clippy::unwrap_used, clippy::panic)]

use std::sync::Arc;
use serde::{Serialize, Deserialize};
use serde_json::json;

use senti_fee_engine::{Formula, FormulaMetadata, ValidationError, ComputeError, Explanation, Jurisdiction};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LoanInput {
    pub principal: f64,
    pub annual_rate_pct: f64,
    pub term_months: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LoanOutput {
    pub monthly_payment: f64,
    pub total_interest: f64,
    pub total_repayment: f64,
}

pub struct SimpleLoanEmiFormula;

impl Formula for SimpleLoanEmiFormula {
    type Input = LoanInput;
    type Output = LoanOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "simple_loan_emi",
            category: "lending",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["KES", "percent", "months"],
            output_unit: "KES",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.principal, "principal")?;
        senti_fee_validators::require_non_negative(input.annual_rate_pct, "annual_rate_pct")?;
        if input.term_months == 0 {
            return Err(ValidationError::new("term_months must be greater than zero")
                .with_field("term_months", "Must be > 0"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let p = input.principal;
        let n = input.term_months as f64;

        let (monthly_payment, total_repayment, total_interest) = if input.annual_rate_pct == 0.0 {
            (p / n, p, 0.0)
        } else {
            let r = input.annual_rate_pct / 12.0 / 100.0;
            let factor = (1.0 + r).powf(n);
            if factor == 1.0 {
                return Err(ComputeError::DivisionByZero("Interest rate calculation underflow".to_string()));
            }
            let m = p * r * factor / (factor - 1.0);
            let total_rep = m * n;
            let total_int = total_rep - p;
            (m, total_rep, total_int)
        };

        Ok(LoanOutput {
            monthly_payment: (monthly_payment * 100.0).round() / 100.0,
            total_interest: (total_interest * 100.0).round() / 100.0,
            total_repayment: (total_repayment * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Loan Monthly Installment (EMI) reducing-balance calculation.",
            "M = P * r * (1+r)^n / ((1+r)^n - 1)",
            "Standard financial accounting textbooks"
        )
        .with_step(
            "Calculate Monthly Interest Rate",
            "r = annual_rate / 12 / 100",
            format!("annual_rate = {}", input.annual_rate_pct),
            format!("{:.6}", input.annual_rate_pct / 12.0 / 100.0)
        )
        .with_step(
            "Compute Monthly Payment",
            "M = P * r * (1+r)^n / ((1+r)^n - 1)",
            format!("P = {}, n = {}", input.principal, input.term_months),
            format!("{:.2}", output.monthly_payment)
        )
    }
}

#[test]
fn test_integration_round_trip() {
    // 1. Registry
    let formula = Arc::new(SimpleLoanEmiFormula);
    senti_fee_registry::register(formula.clone());

    let fetched = senti_fee_registry::get("simple_loan_emi").expect("Formula registered successfully");
    assert_eq!(fetched.metadata().id, "simple_loan_emi");

    // 2. Validate & Compute
    let input = json!({
        "principal": 500000.0,
        "annual_rate_pct": 13.5,
        "term_months": 36
    });

    assert!(fetched.validate_json(&input).is_ok());

    let output = fetched.compute_json(&input).expect("Compute successfully");
    assert_eq!(output["monthly_payment"].as_f64().unwrap(), 16967.64); // verified EMI

    // 3. Explain
    let explanation = fetched.explain_json(&input, &output);
    assert_eq!(explanation.citation, "Standard financial accounting textbooks");
    assert_eq!(explanation.steps.len(), 2);
    let md = senti_fee_explanation::compile_explanation_markdown(&explanation);
    assert!(md.contains("Calculation Explanation"));

    // 4. Audit
    senti_fee_audit::log_execution("simple_loan_emi", "1.0.0", &input, &output);
    let logs = senti_fee_audit::get_audit_logs();
    // The audit log is process-global and other tests in this binary log to it in parallel, so the order is not
    // ours to assert (this failed ~1 run in 7 as logs[0]); assert our entry is there.
    assert!(logs.iter().any(|l| l.formula_id == "simple_loan_emi"), "simple_loan_emi was not logged");

    // 5. Version Selection
    let version = senti_fee_version::select_rule_version(Jurisdiction::Kenya, chrono::NaiveDate::from_ymd_opt(2025, 6, 1).unwrap());
    assert_eq!(version.unwrap(), "KE-2025-02-01");
    let ug_rules = senti_fee_jurisdiction::get_rules(Jurisdiction::Uganda, chrono::NaiveDate::from_ymd_opt(2025, 6, 1).unwrap()).unwrap();
    assert_eq!(ug_rules.vat_standard_rate, 0.18);

    // 6. Graph Execution Order
    let order = senti_fee_graph::build_execution_order(&["simple_loan_emi"]).unwrap();
    assert_eq!(order, vec!["simple_loan_emi".to_string()]);

    // 7. Parallel Execution
    let jobs = vec![senti_fee_parallel::ParallelBatchJob {
        formula_id: "simple_loan_emi".to_string(),
        input: input.clone(),
    }];
    let parallel_results = senti_fee_parallel::execute_batch(jobs);
    assert_eq!(parallel_results.len(), 1);
    assert!(parallel_results[0].result.is_ok());

    // 8. Cache Check
    senti_fee_cache::l1_set("test_key", json!("cached_value"));
    assert_eq!(senti_fee_cache::l1_get("test_key").unwrap().as_str().unwrap(), "cached_value");

    // 9. Benchmark
    let bench = senti_fee_benchmark::benchmark_formula(fetched.as_ref(), &input, 10);
    assert!(bench.elapsed_nanos > 0);
}

#[test]
fn test_total_registry_count() {
    fee::engine::init_formulas();
    let all_formulas = senti_fee_registry::list_all();
    println!("=== TOTAL REGISTERED FORMULAS: {} ===", all_formulas.len());
    assert!(all_formulas.len() >= 260, "Registry should contain all Phase 1 + Phase 2 expanded formulas");
}

#[test]
fn test_no_duplicate_formula_ids() {
    // Calling init_formulas triggers the check. If there are duplicates, registry register will panic.
    fee::engine::init_formulas();
}

#[test]
fn test_category_integration_coverage() {
    fee::engine::init_formulas();
    
    let all_formulas = senti_fee_registry::list_all();
    let mut categories = std::collections::HashSet::new();
    for f in &all_formulas {
        categories.insert(f.metadata().category.to_string());
    }
    
    println!("=== FOUND {} UNIQUE CATEGORIES IN REGISTRY ===", categories.len());
    assert!(categories.len() >= 45, "Registry must cover all 45+ categories");
    
    for cat in &categories {
        let formulas_in_cat: Vec<_> = all_formulas.iter()
            .filter(|f| f.metadata().category == cat)
            .collect();
        assert!(!formulas_in_cat.is_empty(), "Category {} must have at least one formula", cat);
        
        let f = &formulas_in_cat[0];
        let meta = f.metadata();
        assert_eq!(meta.category, cat);
        assert!(!meta.id.is_empty());
    }
}

#[test]
fn test_compute_engines_integration() {
    // 1. Accounting Engine
    let bs = fee::compute_engines::accounting_engine::BalanceSheetMetrics {
        current_assets: 150000.0,
        current_liabilities: 50000.0,
        inventory: 30000.0,
        total_assets: 500000.0,
        total_liabilities: 200000.0,
        retained_earnings: 100000.0,
        earnings_before_interest_and_tax: 60000.0,
        sales: 400000.0,
        equity_market_value: 350000.0,
    };
    let health = fee::compute_engines::accounting_engine::analyze_financial_health(&bs).unwrap();
    assert_eq!(health.current_ratio, 3.0);
    assert_eq!(health.quick_ratio, 2.4);

    // 2. Loan Engine
    let loan_input = fee::compute_engines::loan_engine::LoanEngineInput {
        principal: 10000.0,
        annual_rate_pct: 12.0,
        term_months: 12,
        grace_period_months: 0,
        balloon_payment: 0.0,
        repayment_type: fee::compute_engines::loan_engine::LoanRepaymentType::ReducingBalance,
        start_date: None,
        business_day_convention: None,
        country: None,
    };
    let schedule = fee::compute_engines::loan_engine::generate_schedule(&loan_input).unwrap();
    assert_eq!(schedule.schedule.len(), 12);
    assert_eq!(schedule.schedule[11].closing_balance, 0.0);

    // 3. Payroll Engine
    let payroll_input = fee::compute_engines::payroll_engine::PayrollInput {
        gross_salary: 100000.0,
        allowances: 20000.0,
        benefits: 0.0,
        other_deductions: 5000.0,
        effective_date: Some(chrono::NaiveDate::from_ymd_opt(2025, 1, 1).unwrap()),
    };
    let pay = fee::compute_engines::payroll_engine::calculate_net_pay(&payroll_input).unwrap();
    assert!(pay.gross_pay > 0.0);
    assert!(pay.net_pay > 0.0);

    // 4. Tax Engine
    let tax_input = fee::compute_engines::tax_engine::TaxEngineInput {
        jurisdiction: Jurisdiction::Kenya,
        gross_salary: Some(100000.0),
        sales_revenue: Some(1000000.0),
        vat_exclusive_amount: Some(50000.0),
        effective_date: Some(chrono::NaiveDate::from_ymd_opt(2025, 1, 1).unwrap()),
    };
    let tax_out = fee::compute_engines::tax_engine::compute_taxes(&tax_input).unwrap();
    assert!(tax_out.paye_tax.is_some());
    assert!(tax_out.tot_tax.is_some());
    assert!(tax_out.vat_amount.is_some());
}

#[test]
fn test_category_pipeline_integration() {
    fee::engine::init_formulas();

    let cases = vec![
        ("accounting", "straight_line_depreciation", json!({
            "cost": 10000.0,
            "residual_value": 1000.0,
            "useful_life_years": 5.0
        })),
        ("agriculture", "crop_yield_risk_premium", json!({
            "historical_average_yield": 5000.0,
            "yield_standard_deviation": 10.0,
            "risk_aversion_factor": 0.2
        })),
        ("ai_data_science", "f1_score_metric", json!({
            "true_positives": 80.0,
            "false_positives": 10.0,
            "false_negatives": 10.0
        })),
        ("alt_investments", "alt_investment_calmar_ratio", json!({
            "factor_a": 15.0,
            "factor_b": 10.0
        })),
        ("asset_management", "portfolio_rebalancer", json!({
            "current_values": [4000.0, 6000.0],
            "target_weights_pct": [50.0, 50.0]
        })),
        ("banking", "banking_capital_adequacy_ratio", json!({
            "tier_1_capital": 80000.0,
            "tier_2_capital": 20000.0,
            "risk_weighted_assets": 1000000.0
        })),
        ("banking_risk", "liquidity_coverage_ratio", json!({
            "high_quality_liquid_assets": 120.0,
            "net_cash_outflows_30d": 100.0
        })),
        ("behavioral_finance", "loss_aversion_index", json!({
            "equivalent_gain": 200.0,
            "absolute_loss": 100.0
        })),
        ("capital_markets", "dividend_yield", json!({
            "annual_dividend_per_share": 2.0,
            "share_price": 50.0
        })),
        ("carbon_esg", "scope1_emissions", json!({
            "fuel_quantities": [1000.0, 500.0],
            "emission_factors": [2.68, 2.31]
        })),
        ("commodities", "commodity_forward_price_no_yield", json!({
            "spot_price": 100.0,
            "interest_rate": 0.05,
            "time_to_maturity": 1.0,
            "extra_rate_or_cost": 0.0
        })),
        ("composite_scores", "corporate_financial_health_score", json!({
            "factor_a": 3.0,
            "factor_b": 8.0,
            "factor_c": -2.0,
            "factor_d": 1.0
        })),
        ("corporate_finance", "corporate_finance_cost_of_equity_capm", json!({
            "risk_free_rate": 0.04,
            "beta": 1.2,
            "market_return": 0.10
        })),
        ("crypto", "amm_swap_output", json!({
            "reserve_x": 100000.0,
            "reserve_y": 200000.0,
            "amount_in_x": 1000.0,
            "fee_pct": 0.3
        })),
        ("fin_planning", "income_replacement_need", json!({
            "annual_income": 100000.0,
            "years_to_replace": 10.0,
            "coverage_ratio": 0.70
        })),
        ("fintech", "wallet_float_return", json!({
            "amount": 10000.0,
            "rate": 0.05,
            "period_or_factor": 30.0
        })),
        ("fixed_income", "bond_price_annual", json!({
            "face_value": 1000.0,
            "coupon_rate": 0.05,
            "yield_to_maturity": 0.04,
            "years_to_maturity": 5.0
        })),
        ("forensics", "suspicious_activity_ratio", json!({
            "factor_a": 5.0,
            "factor_b": 100.0
        })),
        ("forex_ext", "forex_direct_quote", json!({
            "rate_or_price": 1.1
        })),
        ("gov_finance", "debt_to_gdp_ratio", json!({
            "amount": 5000000.0,
            "nominal_gdp": 10000000.0
        })),
        ("healthcare", "health_insurance_medical_loss_ratio", json!({
            "claims_paid": 800000.0,
            "quality_improvement_expenses": 50000.0,
            "premium_revenue": 1000000.0
        })),
        ("insurance", "pure_premium", json!({
            "expected_losses": 500000.0,
            "number_of_exposures": 10000.0
        })),
        ("islamic_finance", "murabaha_cost_plus_price", json!({
            "cost": 1000.0,
            "profit_margin_percentage": 0.10
        })),
        ("lending", "reducing_balance_emi", json!({
            "principal": 100000.0,
            "annual_rate": 12.0,
            "terms_months": 12
        })),
        ("m_and_a", "purchase_price_premium", json!({
            "factor_a": 50.0,
            "factor_b": 40.0
        })),
        ("macroeconomics", "money_supply_multiplier", json!({
            "factor_a": 0.1,
            "factor_b": 0.0
        })),
        ("markets", "forex_conversion", json!({
            "amount": 100.0,
            "rate": 130.0,
            "from_currency": "USD",
            "to_currency": "KES"
        })),
        ("microfinance", "group_loan_maximum", json!({
            "group_savings": 50000.0,
            "savings_multiplier": 3.0
        })),
        ("niche_sectors", "hospitality_revpar", json!({
            "factor_a": 10000.0,
            "factor_b": 100.0
        })),
        ("non_profit", "ngo_program_efficiency_ratio", json!({
            "part": 80000.0,
            "total": 100000.0
        })),
        ("payment_systems", "interchange_fee", json!({
            "transaction_amount": 100.0,
            "interchange_rate_pct": 1.5,
            "interchange_flat": 0.10
        })),
        ("payroll", "gross_pay", json!({
            "basic_salary": 80000.0,
            "allowances": 20000.0,
            "commissions": 0.0,
            "bonuses": 0.0
        })),
        ("pe_vc", "equity_pricing", json!({
            "pre_money_valuation": 8000000.0,
            "investment_amount": 2000000.0,
            "pre_money_shares": 10000000.0
        })),
        ("pensions", "defined_benefit_annual_pension", json!({
            "final_salary": 80000.0,
            "accrual_rate": 0.015,
            "years_of_service": 25.0
        })),
        ("personal_finance", "net_worth", json!({
            "assets": 300000.0,
            "liabilities": 100000.0
        })),
        ("project_finance", "debt_service_coverage_ratio", json!({
            "cfads": 120000.0,
            "debt_service": 100000.0
        })),
        ("quantitative_finance", "cash_runway_monte_carlo", json!({
            "initial_cash": 500000.0,
            "monthly_burn": 50000.0,
            "simulations": 1000
        })),
        ("real_estate", "property_gross_rental_yield", json!({
            "annual_rent": 24000.0,
            "property_value": 300000.0
        })),
        ("risk_management", "risk_score_composite", json!({
            "factor_a": 4.0,
            "factor_b": 5.0
        })),
        ("sector_finance", "renewable_capacity_factor", json!({
            "factor_a": 80000.0,
            "factor_b": 10.0
        })),
        ("structured_finance", "asset_pool_balance", json!({
            "balances": [500000.0, 300000.0, 200000.0],
            "rates_or_terms": []
        })),
        ("supply_chain", "inventory_turnover_ratio", json!({
            "cost_of_goods_sold": 500000.0,
            "average_inventory_value": 100000.0
        })),
        ("taxation", "corporate_income_tax", json!({
            "taxable_income": 200000.0,
            "tax_rate": 0.3
        })),
        ("trade_finance", "lc_issuance_fee", json!({
            "lc_amount": 100000.0,
            "issuance_rate_bps": 150.0,
            "days": 90
        })),
        ("treasury", "treasury_cash_ratio", json!({
            "cash_and_equivalents": 50000.0,
            "marketable_securities": 30000.0,
            "current_liabilities": 100000.0
        })),
        ("wealth_management", "rebalancing_threshold_trigger", json!({
            "current_weight": 0.55,
            "target_weight": 0.50,
            "tolerance": 0.05
        })),
    ];

    for (cat_name, formula_id, input) in cases {
        let f = senti_fee_registry::get(formula_id)
            .unwrap_or_else(|| panic!("Formula not registered: {}", formula_id));
        let meta = f.metadata();
        assert_eq!(meta.category, cat_name, "Category mismatch for {}", formula_id);

        // Run through full pipeline
        assert!(f.validate_json(&input).is_ok(), "Validation failed for {}", formula_id);
        let out = f.compute_json(&input).unwrap_or_else(|e| panic!("Compute failed for {}: {:?}", formula_id, e));
        let explanation = f.explain_json(&input, &out);
        assert!(!explanation.summary.is_empty(), "Explanation summary empty for {}", formula_id);
        
        senti_fee_audit::log_execution(formula_id, meta.version, &input, &out);
    }
}



