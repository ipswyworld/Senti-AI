// F-3: known-value tests for fee/ formulas outside Kenyan tax. Each expected figure is a textbook result worked out
// independently of the code (shown in the comment), so a change to a formula's arithmetic, units or rounding fails here.
#![allow(clippy::unwrap_used)]

use fee::formulas::{accounting, capital_markets, corporate_finance, fixed_income, insurance, lending, real_estate};
use fee::Formula;

fn check<F: Formula>(f: F, input: F::Input) -> F::Output {
    f.validate(&input).unwrap();
    f.compute(&input).unwrap()
}

// ---- corporate finance ----------------------------------------------------------------------------------------------

#[test]
fn npv_three_year_annuity_at_10_percent() {
    use corporate_finance::formulas::{NpvFormula, NpvInput};
    // 500 x (1/1.1 + 1/1.21 + 1/1.331) = 500 x 2.486852 = 1243.43; minus 1000 invested
    let out = check(NpvFormula, NpvInput { discount_rate: 0.10, initial_investment: 1000.0, cash_flows: vec![500.0; 3] });
    assert_eq!(out.value, 243.43);
}

#[test]
fn irr_single_period_and_three_year_annuity() {
    use corporate_finance::formulas::{IrrFormula, IrrInput};
    // 1000 -> 1100 in one year is exactly 10%
    assert_eq!(check(IrrFormula, IrrInput { initial_investment: 1000.0, cash_flows: vec![1100.0] }).value, 10.00);
    // 500 a year for 3 years on 1000: annuity factor 2.0 solves at r = 23.375%
    assert_eq!(check(IrrFormula, IrrInput { initial_investment: 1000.0, cash_flows: vec![500.0; 3] }).value, 23.38);
}

#[test]
fn payback_period_interpolates_within_the_year() {
    use corporate_finance::formulas::{IrrInput, PaybackPeriodFormula};
    // 400 + 400 = 800 after two years; the remaining 200 is half of year three
    assert_eq!(check(PaybackPeriodFormula, IrrInput { initial_investment: 1000.0, cash_flows: vec![400.0; 3] }).value, 2.50);
    let never = PaybackPeriodFormula.compute(&IrrInput { initial_investment: 1000.0, cash_flows: vec![100.0; 3] });
    assert!(never.is_err(), "an investment never paid back must be an error, not a number");
}

#[test]
fn profitability_index_is_pv_over_investment() {
    use corporate_finance::formulas::{NpvInput, ProfitabilityIndexFormula};
    // 1243.43 / 1000
    let out = check(ProfitabilityIndexFormula, NpvInput { discount_rate: 0.10, initial_investment: 1000.0, cash_flows: vec![500.0; 3] });
    assert_eq!(out.value, 1.24);
}

// ---- fixed income ---------------------------------------------------------------------------------------------------

#[test]
fn bond_at_par_prices_at_face_value() {
    use fixed_income::formulas::{BondPriceAnnualFormula, BondPriceSemiannualFormula, BondPricingInput};
    let par = |c: f64, y: f64| BondPricingInput { face_value: 1000.0, coupon_rate: c, yield_to_maturity: y, years_to_maturity: 10.0 };
    assert_eq!(check(BondPriceAnnualFormula, par(0.05, 0.05)).value, 1000.00);
    assert_eq!(check(BondPriceSemiannualFormula, par(0.06, 0.06)).value, 1000.00);
}

#[test]
fn premium_bond_annual_coupon() {
    use fixed_income::formulas::{BondPriceAnnualFormula, BondPricingInput};
    // coupons 60 x 7.721735 = 463.30; face 1000 / 1.05^10 = 613.91; total 1077.22
    let out = check(BondPriceAnnualFormula, BondPricingInput {
        face_value: 1000.0, coupon_rate: 0.06, yield_to_maturity: 0.05, years_to_maturity: 10.0 });
    assert_eq!(out.value, 1077.22);
}

// ---- lending --------------------------------------------------------------------------------------------------------

#[test]
fn amortization_first_row_of_a_12_percent_loan() {
    use lending::formulas::{AmortizationRowInput, AmortizationScheduleRowFormula};
    // interest 100000 x 1% = 1000; the rest of the 2224.44 payment repays principal
    let out = check(AmortizationScheduleRowFormula, AmortizationRowInput { balance: 100_000.0, annual_rate: 0.12, monthly_payment: 2224.44 });
    assert_eq!((out.interest_payment, out.principal_payment, out.remaining_balance), (1000.00, 1224.44, 98_775.56));
}

#[test]
fn loan_to_value_in_percent() {
    use lending::formulas::{LTVInput, LoanToValueRatioFormula};
    // 800k on a 1m asset. Note: the value comes back in a field named `apr_pct` (wrong output type; queue F-3)
    let out = check(LoanToValueRatioFormula, LTVInput { loan_amount: 800_000.0, asset_value: 1_000_000.0 });
    assert_eq!(out.apr_pct, 80.00);
}

// ---- capital markets, accounting, insurance --------------------------------------------------------------------------

#[test]
fn dividend_yield_and_pe() {
    use capital_markets::formulas::{DivYieldInput, DividendYieldFormula, PeInput, PeRatioFormula};
    assert_eq!(check(DividendYieldFormula, DivYieldInput { annual_dividend_per_share: 5.0, share_price: 100.0 }).value, 5.00);
    assert_eq!(check(PeRatioFormula, PeInput { price: 50.0, eps: 2.5 }).value, 20.00);
}

#[test]
fn liquidity_ratios() {
    use accounting::formulas::{CurrentRatioFormula, QuickRatioFormula, QuickRatioInput, RatioInput};
    assert_eq!(check(CurrentRatioFormula, RatioInput { current_assets: 200.0, current_liabilities: 100.0 }).value, 2.00);
    // (cash 50 + receivables 70) / 100
    assert_eq!(check(QuickRatioFormula, QuickRatioInput { cash: 50.0, receivables: 70.0, current_liabilities: 100.0 }).value, 1.20);
}

#[test]
fn insurance_loss_and_combined_ratio() {
    use insurance::formulas::{CombinedRatioFormula, CombinedRatioInput, LossRatioFormula, RatioInput};
    assert_eq!(check(LossRatioFormula, RatioInput { incurred_losses: 650.0, earned_premium: 1000.0 }).value, 65.00);
    assert_eq!(check(CombinedRatioFormula, CombinedRatioInput { loss_ratio: 65.0, expense_ratio: 30.0 }).value, 95.00);
}

#[test]
fn cash_on_cash_return_actually_computes_gross_rental_yield() {
    use real_estate::formulas::{CashOnCashReturnFormula, YieldInput};
    // DEFECT pinned (queue F-3): true cash-on-cash is annual pre-tax cash flow / cash invested. This formula divides
    // gross rent by property value (gross yield): 12,000 / 200,000 = 6%. Pinned so a fix is a deliberate change.
    let out = check(CashOnCashReturnFormula, YieldInput { annual_rent: 12_000.0, property_value: 200_000.0 });
    assert_eq!(out.value, 6.00);
}
