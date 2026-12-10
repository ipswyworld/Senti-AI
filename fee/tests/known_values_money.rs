// F-3 (continued): known-value tests for the money formulas customers use — lending, banking, payroll (non-Kenya-tax),
// fixed income, insurance, accounting, treasury, microfinance/SACCO, pensions and real estate.
//
// Every expected figure was worked by hand from the formula's textbook definition (the arithmetic is in the comment
// next to it) and cross-checked with an independent calculation written as explicit sums (e.g. an annuity as
// sum of pmt / (1+r)^t, not the crate's closed form). None was copied from the code's own output. Results are compared
// after the crate's documented rounding (2 decimals for amounts/percent, 6 decimals for decimal rates).
#![allow(clippy::unwrap_used)]

use fee::formulas::{
    accounting, banking, fixed_income, insurance, lending, microfinance, payroll, pensions, real_estate, treasury,
};
use fee::Formula;

fn check<F: Formula>(f: F, input: F::Input) -> F::Output {
    f.validate(&input).unwrap();
    f.compute(&input).unwrap()
}

// ==== lending =========================================================================================================

#[test]
fn reducing_balance_emi_one_year_at_12_percent() {
    use lending::formulas::{ReducingBalanceEmiFormula, ReducingBalanceEmiInput};
    // r = 12%/12 = 1% a month, n = 12. Annuity factor sum_{t=1..12} 1/1.01^t = 11.255077
    // EMI = 100,000 / 11.255077 = 8,884.88; total interest = 8,884.8789 x 12 - 100,000 = 6,618.55
    let out = check(ReducingBalanceEmiFormula, ReducingBalanceEmiInput { principal: 100_000.0, annual_rate: 0.12, terms_months: 12 });
    assert_eq!((out.emi, out.total_interest), (8_884.88, 6_618.55));
}

#[test]
fn flat_rate_emi_charges_interest_on_the_original_principal() {
    use lending::formulas::{FlatRateEmiFormula, ReducingBalanceEmiInput};
    // interest = 120,000 x 10% x 2 years = 24,000; instalment = (120,000 + 24,000) / 24 = 6,000
    let out = check(FlatRateEmiFormula, ReducingBalanceEmiInput { principal: 120_000.0, annual_rate: 0.10, terms_months: 24 });
    assert_eq!((out.emi, out.total_interest), (6_000.00, 24_000.00));
}

#[test]
fn bullet_loan_repays_principal_and_simple_interest_at_maturity() {
    use lending::formulas::{BulletPaymentLoanFormula, ReducingBalanceEmiInput};
    // interest = 100,000 x 12% x 6/12 = 6,000; single payment = 106,000
    let out = check(BulletPaymentLoanFormula, ReducingBalanceEmiInput { principal: 100_000.0, annual_rate: 0.12, terms_months: 6 });
    assert_eq!((out.emi, out.total_interest), (106_000.00, 6_000.00));
}

#[test]
fn balloon_is_the_balance_left_when_the_term_ends() {
    use lending::formulas::{BalloonInput, BalloonPaymentLoanFormula};
    // Payment amortises over 12 months at 1%/month: 8,884.88 (as above). The loan ends after 6 payments, so the
    // balloon is the PV of the 6 payments not made: 8,884.8789 x sum_{t=1..6} 1/1.01^t = 8,884.8789 x 5.795476
    // = 51,492.11 (cross-check: rolling the balance forward b = b x 1.01 - 8,884.8789 six times gives the same).
    let out = check(BalloonPaymentLoanFormula, BalloonInput {
        principal: 100_000.0, annual_rate: 0.12, amortization_months: 12, loan_term_months: 6 });
    assert_eq!((out.monthly_payment, out.balloon_payment), (8_884.88, 51_492.11));
}

#[test]
fn adjustable_rate_mortgage_resets_to_index_plus_margin() {
    use lending::formulas::{ARMInput, AdjustableRateMortgagePaymentFormula};
    // fully indexed rate = 4.00% + 2.25% = 6.25%. Payment on 200,000 over 360 months at 6.25%/12 = 0.5208333%/month:
    // 200,000 / sum_{t=1..360} 1/(1.005208333)^t = 200,000 / 162.4122 = 1,231.43 (the standard 30-year 6.25% figure).
    // Fixed (queue F-3): the rate used to be rounded to 2 decimals as a fraction, so 0.0625 came back as 0.06.
    let out = check(AdjustableRateMortgagePaymentFormula, ARMInput {
        current_balance: 200_000.0, current_index: 0.04, margin: 0.0225, remaining_months: 360 });
    assert_eq!(out.new_payment, 1_231.43);
    assert_eq!(out.fully_indexed_rate, 0.0625);
}

#[test]
fn apr_includes_upfront_fees() {
    use lending::formulas::{APRInput, AnnualPercentageRateFormula};
    // 10,000 at 12% for 12 months: payment 888.4879 (EMI as above / 10). The borrower only receives 10,000 - 500 = 9,500,
    // so the APR is the monthly rate i with sum_{t=1..12} 888.4879 / (1+i)^t = 9,500. Bisection gives
    // i = 1.821325%/month; APR (nominal, x12) = 21.86%.
    let out = check(AnnualPercentageRateFormula, APRInput { principal: 10_000.0, fees: 500.0, nominal_rate: 0.12, term_months: 12 });
    assert_eq!(out.apr_pct, 21.86);
}

#[test]
fn credit_risk_building_blocks() {
    use lending::formulas::{
        CreditLossInput, CreditLossRateFormula, CreditUtilizationInput, CreditUtilizationRatioFormula, EADInput,
        ExpectedLossFormula, ExpectedLossInput, ExposureAtDefaultFormula, LGDInput, LossGivenDefaultFormula, PDInput,
        ProbabilityOfDefaultFormula,
    };
    // utilisation = 2,500 / 10,000 = 25%
    assert_eq!(check(CreditUtilizationRatioFormula, CreditUtilizationInput { outstanding_balance: 2_500.0, credit_limit: 10_000.0 }).apr_pct, 25.00);
    // net credit loss = (500 charge-offs - 100 recoveries) / 20,000 average loans = 2%
    assert_eq!(check(CreditLossRateFormula, CreditLossInput { charge_offs: 500.0, recoveries: 100.0, average_outstanding_loans: 20_000.0 }).apr_pct, 2.00);
    // PD = 25 defaults / 1,000 borrowers = 2.5%
    assert_eq!(check(ProbabilityOfDefaultFormula, PDInput { defaults: 25.0, total_borrowers: 1_000.0 }).apr_pct, 2.50);
    // LGD = (1,000 exposure - 400 recovered) / 1,000 = 60%
    assert_eq!(check(LossGivenDefaultFormula, LGDInput { default_exposure: 1_000.0, net_recoveries: 400.0 }).apr_pct, 60.00);
    // EAD = drawn 800 + undrawn 200 x CCF 50% = 900
    assert_eq!(check(ExposureAtDefaultFormula, EADInput { outstanding_balance: 800.0, undrawn_limit: 200.0, credit_conversion_factor: 0.5 }).value, 900.00);
    // EL = PD 2% x LGD 45% x EAD 1,000,000 = 9,000
    assert_eq!(check(ExpectedLossFormula, ExpectedLossInput { pd: 0.02, lgd: 0.45, ead: 1_000_000.0 }).value, 9_000.00);
}

#[test]
fn altman_z_score_public_manufacturer() {
    use lending::formulas::{AltmanZInput, AltmanZScoreFormula};
    // Altman (1968): Z = 1.2 X1 + 1.4 X2 + 3.3 X3 + 0.6 X4 + 0.999 X5, total assets 1,000
    // X1 = WC 100/1000 = 0.10, X2 = RE 200/1000 = 0.20, X3 = EBIT 150/1000 = 0.15, X4 = MVE 600 / TL 400 = 1.5,
    // X5 = sales 1000/1000 = 1.0 -> 0.12 + 0.28 + 0.495 + 0.90 + 0.999 = 2.794 -> 2.79 (grey zone)
    let out = check(AltmanZScoreFormula, AltmanZInput {
        working_capital: 100.0, retained_earnings: 200.0, ebit: 150.0, market_value_equity: 600.0,
        sales: 1_000.0, total_assets: 1_000.0, total_liabilities: 400.0 });
    assert_eq!(out.value, 2.79);
}

#[test]
fn card_interest_refinance_settlement_and_pricing() {
    use lending::formulas::{
        ConsolidationInput, DebtConsolidationSavingsFormula, DebtSettlementSavingsFormula, RefinanceBreakevenFormula,
        RefinanceInput, RevolvingCreditInput, RevolvingCreditInterestFormula, RiskBasedPricingInput,
        RiskBasedPricingRateFormula, SettlementInput,
    };
    // average daily balance 1,000 x (18% / 365) x 30 days = 14.79
    assert_eq!(check(RevolvingCreditInterestFormula, RevolvingCreditInput { average_daily_balance: 1_000.0, apr: 0.18, days_in_billing_cycle: 30 }).value, 14.79);
    // closing costs 3,000 / monthly saving (1,500 - 1,300) = 15 months to break even
    assert_eq!(check(RefinanceBreakevenFormula, RefinanceInput { current_payment: 1_500.0, new_payment: 1_300.0, refinance_closing_costs: 3_000.0 }).value, 15.00);
    // settle 10,000 at 40% = 4,000 paid, less 500 fees -> saved 10,000 - 4,000 - 500 = 5,500
    assert_eq!(check(DebtSettlementSavingsFormula, SettlementInput { outstanding_balance: 10_000.0, settlement_offer_pct: 0.40, settlement_fees: 500.0 }).value, 5_500.00);
    // score 720 sits in the 700-749 band: base 5% + 2% premium = 7%
    assert_eq!(check(RiskBasedPricingRateFormula, RiskBasedPricingInput { base_rate: 0.05, credit_score: 720 }).apr_pct, 7.00);
    // 20,000 over 36 months: at 18% (1.5%/month) the payment is 20,000 / 27.660684 = 723.0479; at 10% (0.8333%/month)
    // it is 20,000 / 30.991236 = 645.3437. Saving = (723.0479 - 645.3437) x 36 = 2,797.35
    assert_eq!(check(DebtConsolidationSavingsFormula, ConsolidationInput {
        total_debt: 20_000.0, current_weighted_apr: 0.18, new_consolidation_apr: 0.10, term_months: 36 }).value, 2_797.35);
}

// ==== banking =========================================================================================================

#[test]
fn compound_and_simple_interest() {
    use banking::formulas::{CompoundInterestFormula, CompoundInterestInput, SimpleInterestFormula, SimpleInterestInput};
    // 1,000 at 5% compounded monthly for 10 years: 1,000 x (1 + 0.05/12)^120 = 1,000 x 1.6470095 = 1,647.01
    let ci = check(CompoundInterestFormula, CompoundInterestInput { principal: 1_000.0, rate: 0.05, compounding_periods: 12, years: 10.0 });
    assert_eq!((ci.future_value, ci.interest_earned), (1_647.01, 647.01));
    // 1,000 x 5% x 3 = 150 simple interest
    let si = check(SimpleInterestFormula, SimpleInterestInput { principal: 1_000.0, rate: 0.05, years: 3.0 });
    assert_eq!((si.future_value, si.interest_earned), (1_150.00, 150.00));
}

#[test]
fn apy_and_continuous_compounding() {
    use banking::formulas::{APYInput, AnnualPercentageYieldFormula, ContinuousCompoundingFormula, SimpleInterestInput};
    // 12% nominal compounded monthly: (1.01)^12 - 1 = 12.6825% -> 12.68
    assert_eq!(check(AnnualPercentageYieldFormula, APYInput { nominal_rate: 0.12, compounding_periods: 12 }).apy_pct, 12.68);
    // 1,000 x e^(0.05 x 10) = 1,000 x 1.6487213 = 1,648.72
    assert_eq!(check(ContinuousCompoundingFormula, SimpleInterestInput { principal: 1_000.0, rate: 0.05, years: 10.0 }).value, 1_648.72);
}

#[test]
fn time_value_of_money() {
    use banking::formulas::{FutureValueFormula, FutureValueInput, PresentValueFormula, PresentValueInput};
    // PV of 1,000 in 2 years at 10% = 1,000 / 1.21 = 826.45; FV of 1,000 in 2 years at 10% = 1,210
    assert_eq!(check(PresentValueFormula, FutureValueInput { future_value: 1_000.0, rate: 0.10, years: 2.0 }).value, 826.45);
    assert_eq!(check(FutureValueFormula, PresentValueInput { present_value: 1_000.0, rate: 0.10, years: 2.0 }).value, 1_210.00);
}

#[test]
fn banking_npv_and_irr_with_time_zero_flow() {
    use banking::formulas::{IRRInput, InternalRateOfReturnFormula, NPVInput, NetPresentValueFormula};
    // flows at t = 0..3: -1,000 + 500/1.1 + 500/1.21 + 500/1.331 = -1,000 + 1,243.43 = 243.43
    let flows = vec![-1_000.0, 500.0, 500.0, 500.0];
    assert_eq!(check(NetPresentValueFormula, NPVInput { discount_rate: 0.10, cash_flows: flows.clone() }).value, 243.43);
    // IRR: annuity factor 1,000/500 = 2.0 over 3 years -> r = 23.375% -> 23.38; and 1,000 -> 1,100 in a year is 10%
    assert_eq!(check(InternalRateOfReturnFormula, IRRInput { cash_flows: flows }).apy_pct, 23.38);
    assert_eq!(check(InternalRateOfReturnFormula, IRRInput { cash_flows: vec![-1_000.0, 1_100.0] }).apy_pct, 10.00);
}

#[test]
fn rules_of_72_and_115() {
    use banking::formulas::{RuleOf115Formula, RuleOf72Formula, RuleRateInput};
    // 72 / 8 = 9 years to double; 115 / 5 = 23 years to triple
    assert_eq!(check(RuleOf72Formula, RuleRateInput { rate: 0.08 }).years, 9.00);
    assert_eq!(check(RuleOf115Formula, RuleRateInput { rate: 0.05 }).years, 23.00);
}

#[test]
fn bank_prudential_ratios() {
    use banking::formulas::{
        BankingEfficiencyRatioFormula, BankingEfficiencyRatioInput, CARInput, CapitalAdequacyRatioFormula,
        DSCRInput, DebtServiceCoverageRatioFormula, NIMInput, NetInterestMarginFormula, TexasRatioFormula,
        TexasRatioInput,
    };
    // CAR = (tier 1 80 + tier 2 20) / RWA 800 = 12.5%
    assert_eq!(check(CapitalAdequacyRatioFormula, CARInput { tier_1_capital: 80.0, tier_2_capital: 20.0, risk_weighted_assets: 800.0 }).apy_pct, 12.50);
    // NIM = (interest income 900 - interest expense 400) / earning assets 10,000 = 5%
    assert_eq!(check(NetInterestMarginFormula, NIMInput { interest_income: 900.0, interest_expense: 400.0, average_earning_assets: 10_000.0 }).apy_pct, 5.00);
    // DSCR = NOI 150,000 / debt service 120,000 = 1.25x
    assert_eq!(check(DebtServiceCoverageRatioFormula, DSCRInput { net_operating_income: 150_000.0, total_debt_service: 120_000.0 }).dscr, 1.25);
    // Texas ratio = (NPAs 50 + 90-day past due 10) / (tangible common equity 100 + reserves 20) = 60/120 = 0.5
    assert_eq!(check(TexasRatioFormula, TexasRatioInput {
        non_performing_assets: 50.0, loans_past_due_90_days: 10.0, tangible_common_equity: 100.0, loan_loss_reserves: 20.0 }).ratio, 0.50);
    // efficiency = non-interest expense 600 / (NII 800 + non-interest income 200) = 60%
    assert_eq!(check(BankingEfficiencyRatioFormula, BankingEfficiencyRatioInput {
        non_interest_expenses: 600.0, net_interest_income: 800.0, non_interest_income: 200.0 }).ratio_pct, 60.00);
}

#[test]
fn risk_weighted_assets_and_average_daily_balance() {
    use banking::formulas::{
        AverageDailyBalanceFormula, DailyBalance, DailyBalancesInput, RWAInput, RiskWeightedAssetsFormula, WeightedAsset,
    };
    // 100 cash at 0% + 200 mortgages at 50% + 300 corporate loans at 100% = 0 + 100 + 300 = 400
    let rwa = check(RiskWeightedAssetsFormula, RWAInput { assets: vec![
        WeightedAsset { value: 100.0, weight: 0.0 }, WeightedAsset { value: 200.0, weight: 0.5 }, WeightedAsset { value: 300.0, weight: 1.0 }] });
    assert_eq!(rwa.total_rwa, 400.00);
    // (1,000 x 10 days + 2,000 x 20 days) / 30 days = 50,000 / 30 = 1,666.67
    let adb = check(AverageDailyBalanceFormula, DailyBalancesInput { balances: vec![
        DailyBalance { balance: 1_000.0, days: 10 }, DailyBalance { balance: 2_000.0, days: 20 }] });
    assert_eq!(adb.value, 1_666.67);
}

#[test]
fn banking_bond_approximations_and_gap() {
    use banking::formulas::{
        InterestRateRiskGapInput, InterestRateRiskGapSensitivityFormula, ModifiedDurationApproxFormula,
        ModifiedDurationApproxInput, YieldToMaturityApproxFormula, YieldToMaturityApproxInput,
    };
    // approx YTM = [60 + (1,000 - 950)/10] / [(1,000 + 950)/2] = 65 / 975 = 6.6667% -> 6.67
    assert_eq!(check(YieldToMaturityApproxFormula, YieldToMaturityApproxInput {
        annual_coupon_payment: 60.0, face_value: 1_000.0, purchase_price: 950.0, years_to_maturity: 10.0 }).yield_pct, 6.67);
    // modified duration = 7.0 / (1 + 6%/2) = 6.7961 -> 6.80
    assert_eq!(check(ModifiedDurationApproxFormula, ModifiedDurationApproxInput {
        macaulay_duration: 7.0, yield_to_maturity_pct: 6.0, coupon_payments_per_year: 2.0 }).modified_duration, 6.80);
    // gap = 500 - 300 = 200; +1% rates -> NII +2
    let gap = check(InterestRateRiskGapSensitivityFormula, InterestRateRiskGapInput {
        rate_sensitive_assets: 500.0, rate_sensitive_liabilities: 300.0, rate_change_pct: 1.0 });
    assert_eq!((gap.gap, gap.nii_impact), (200.00, 2.00));
}

// ==== fixed income ====================================================================================================

#[test]
fn approximate_ytm_and_current_yield_keep_basis_point_precision() {
    use fixed_income::formulas::{BondCurrentYieldFormula, BondYieldToMaturityApproxFormula, CurrentYieldInput, YtmApproxInput};
    // approx YTM = [60 + 50/10] / 975 = 0.0666667. Fixed (queue F-3): decimal rates were rounded to 2 places, so this
    // came back as 0.07 (7%), half a percentage point off.
    let ytm = check(BondYieldToMaturityApproxFormula, YtmApproxInput { face_value: 1_000.0, price: 950.0, coupon_rate: 0.06, years_to_maturity: 10.0 });
    assert_eq!(ytm.value, 0.066667);
    // current yield = 60 / 950 = 0.0631579
    let cy = check(BondCurrentYieldFormula, CurrentYieldInput { face_value: 1_000.0, coupon_rate: 0.06, price: 950.0 });
    assert_eq!(cy.value, 0.063158);
}

#[test]
fn approximate_yield_to_call() {
    use fixed_income::formulas::{BondYieldToCallApproxFormula, YtcApproxInput};
    // [70 + (1,020 call - 1,050 price)/3] / [(1,020 + 1,050)/2] = (70 - 10) / 1,035 = 0.0579710
    let out = check(BondYieldToCallApproxFormula, YtcApproxInput {
        face_value: 1_000.0, price: 1_050.0, call_price: 1_020.0, coupon_rate: 0.07, years_to_call: 3.0 });
    assert_eq!(out.value, 0.057971);
}

#[test]
fn macaulay_modified_duration_and_convexity_of_a_par_bond() {
    use fixed_income::formulas::{BondConvexityFormula, BondDurationMacaulayFormula, BondDurationModifiedFormula, BondPricingInput};
    // 5-year 5% annual coupon at 5% yield (par, price 1,000). PVs: 47.619, 45.351, 43.192, 41.135, 822.702
    // Macaulay = (1x47.619 + 2x45.351 + 3x43.192 + 4x41.135 + 5x822.702) / 1,000 = 4.54595 -> 4.55
    // Modified = 4.54595 / 1.05 = 4.32948 -> 4.33
    // Convexity = sum t(t+1) PV_t / (P (1+y)^2) = 26,389.43 / (1,000 x 1.1025) = 23.936 -> 23.94
    let bond = BondPricingInput { face_value: 1_000.0, coupon_rate: 0.05, yield_to_maturity: 0.05, years_to_maturity: 5.0 };
    assert_eq!(check(BondDurationMacaulayFormula, bond.clone()).value, 4.55);
    assert_eq!(check(BondDurationModifiedFormula, bond.clone()).value, 4.33);
    assert_eq!(check(BondConvexityFormula, bond).value, 23.94);
}

#[test]
fn modified_duration_is_not_computed_from_a_rounded_macaulay() {
    use fixed_income::formulas::{BondDurationModifiedFormula, BondPricingInput};
    // 2-year 4% annual coupon at 4%: PVs 38.4615 and 961.5385; Macaulay = (38.4615 + 2 x 961.5385)/1,000 = 1.961538
    // Modified = 1.961538 / 1.04 = 1.886095 -> 1.89. Fixed (queue F-3): it used to divide the ROUNDED Macaulay
    // (1.96 / 1.04 = 1.8846 -> 1.88).
    let out = check(BondDurationModifiedFormula, BondPricingInput {
        face_value: 1_000.0, coupon_rate: 0.04, yield_to_maturity: 0.04, years_to_maturity: 2.0 });
    assert_eq!(out.value, 1.89);
}

#[test]
fn zero_coupon_price_and_yield() {
    use fixed_income::formulas::{BondPriceZeroCouponFormula, BondPricingInput, BondYieldZeroCouponFormula, ZeroCouponYieldInput};
    // price = 1,000 / 1.05^10 = 1,000 / 1.6288946 = 613.91
    let price = check(BondPriceZeroCouponFormula, BondPricingInput { face_value: 1_000.0, coupon_rate: 0.0, yield_to_maturity: 0.05, years_to_maturity: 10.0 });
    assert_eq!(price.value, 613.91);
    // a zero bought at 500 that pays 1,000 in 10 years: (1,000/500)^(1/10) - 1 = 2^0.1 - 1 = 0.0717735.
    // Fixed (queue F-3): the price used to be read from a field called `coupon_rate`, and the rate rounded to 0.07.
    let y = check(BondYieldZeroCouponFormula, ZeroCouponYieldInput { face_value: 1_000.0, price: 500.0, years_to_maturity: 10.0 });
    assert_eq!(y.value, 0.071773);
}

#[test]
fn one_period_forward_rate_from_spot_rates() {
    use fixed_income::formulas::{BondForwardRateOnePeriodFormula, ForwardRateInput};
    // 1y spot 5%, 2y spot 6%: f(1,2) = 1.06^2 / 1.05 - 1 = 1.1236 / 1.05 - 1 = 0.0700952
    let out = check(BondForwardRateOnePeriodFormula, ForwardRateInput { long_spot_rate: 0.06, short_spot_rate: 0.05, long_periods: 2.0, short_periods: 1.0 });
    assert_eq!(out.value, 0.070095);
}

#[test]
fn price_change_from_duration_and_convexity() {
    use fixed_income::formulas::{BondPriceChangeConvexityFormula, BondPriceChangeDurationFormula, PriceChangeConvexityInput, PriceChangeDurationInput};
    // dP = -D_mod x dy x P = -5 x 0.01 x 1,000 = -50
    assert_eq!(check(BondPriceChangeDurationFormula, PriceChangeDurationInput { price: 1_000.0, modified_duration: 5.0, delta_yield: 0.01 }).value, -50.00);
    // dP = (-5 x 0.01 + 0.5 x 30 x 0.01^2) x 1,000 = (-0.05 + 0.0015) x 1,000 = -48.50
    assert_eq!(check(BondPriceChangeConvexityFormula, PriceChangeConvexityInput {
        price: 1_000.0, modified_duration: 5.0, convexity: 30.0, delta_yield: 0.01 }).value, -48.50);
}

#[test]
fn effective_duration_and_convexity() {
    use fixed_income::formulas::{BondConvexityEffectiveFormula, BondDurationEffectiveFormula, EffectiveInput};
    // yields -/+ 1%: prices 1,021 and 980 around 1,000.
    // effective duration = (1,021 - 980) / (2 x 1,000 x 0.01) = 41 / 20 = 2.05
    // effective convexity = (1,021 + 980 - 2,000) / (1,000 x 0.01^2) = 1 / 0.1 = 10
    let e = EffectiveInput { price_down: 1_021.0, price_up: 980.0, initial_price: 1_000.0, delta_yield: 0.01 };
    assert_eq!(check(BondDurationEffectiveFormula, e.clone()).value, 2.05);
    assert_eq!(check(BondConvexityEffectiveFormula, e).value, 10.00);
}

#[test]
fn holding_period_and_real_returns() {
    use fixed_income::formulas::{BondRealYieldFormula, BondTotalReturnFormula, RealYieldInput, YieldReturnInput};
    // bought 950, sold 1,000, coupon 60: (1,000 + 60 - 950) / 950 = 110 / 950 = 11.58%
    assert_eq!(check(BondTotalReturnFormula, YieldReturnInput { starting_price: 950.0, ending_price: 1_000.0, coupon_received: 60.0 }).value, 11.58);
    // Fisher: 1.08 / 1.03 - 1 = 4.854% -> 4.85
    assert_eq!(check(BondRealYieldFormula, RealYieldInput { nominal_yield: 0.08, inflation_rate: 0.03 }).value, 4.85);
}

#[test]
fn accrued_interest_conventions() {
    use fixed_income::formulas::{AccruedInput, BondAccruedInterest30360Formula, BondAccruedInterestActualActualFormula};
    // 30/360: 60 annual coupon x 90/360 = 15.00
    let thirty = AccruedInput { annual_coupon: 60.0, days_since_last_coupon: 90.0, days_in_coupon_period: 180.0, from_date: None, to_date: None };
    assert_eq!(check(BondAccruedInterest30360Formula, thirty).value, 15.00);
    // actual/actual with day counts: 60 x 91/182 = 30.00 (as the code's day-count fallback is defined)
    let act = AccruedInput { annual_coupon: 60.0, days_since_last_coupon: 91.0, days_in_coupon_period: 182.0, from_date: None, to_date: None };
    assert_eq!(check(BondAccruedInterestActualActualFormula, act).value, 30.00);
}

#[test]
fn convertible_bond_ratios() {
    use fixed_income::formulas::{BondConversionPremiumFormula, BondConversionRatioFormula, BondConversionValueFormula, ConvertibleInput};
    // ratio = 1,000 par / 25 conversion price = 40 shares; value = 40 x 30 = 1,200; premium = (1,300 - 1,200)/1,200 = 8.33%
    let c = ConvertibleInput { bond_par_value: 1_000.0, conversion_price: 25.0, stock_price: 30.0, convertible_bond_price: 1_300.0 };
    assert_eq!(check(BondConversionRatioFormula, c.clone()).value, 40.00);
    assert_eq!(check(BondConversionValueFormula, c.clone()).value, 1_200.00);
    assert_eq!(check(BondConversionPremiumFormula, c).value, 8.33);
}

// ==== payroll (generic, not Kenyan tax) ===============================================================================

#[test]
fn gross_to_net_pay_and_employer_cost() {
    use payroll::formulas::{
        EffectiveTaxInput, EffectiveTaxRateEmployeeFormula, EmployerCostInput, GrossPayFormula, GrossPayInput,
        NetPayFormula, NetPayInput, TotalPayrollCostEmployerFormula,
    };
    // gross = 50,000 basic + 10,000 allowances + 5,000 commission + 2,000 bonus = 67,000
    assert_eq!(check(GrossPayFormula, GrossPayInput { basic_salary: 50_000.0, allowances: 10_000.0, commissions: 5_000.0, bonuses: 2_000.0 }).value, 67_000.00);
    // net = 67,000 - 15,000 statutory - 3,000 voluntary = 49,000
    assert_eq!(check(NetPayFormula, NetPayInput { gross_pay: 67_000.0, statutory_deductions: 15_000.0, voluntary_deductions: 3_000.0 }).value, 49_000.00);
    // employer cost = 67,000 + 3,350 pension + 1,000 FBT = 71,350
    assert_eq!(check(TotalPayrollCostEmployerFormula, EmployerCostInput { gross_pay: 67_000.0, employer_pension: 3_350.0, employer_fbt: 1_000.0 }).value, 71_350.00);
    // effective tax = 15,000 / 67,000 = 22.388% -> 22.39
    assert_eq!(check(EffectiveTaxRateEmployeeFormula, EffectiveTaxInput { total_tax: 15_000.0, gross_pay: 67_000.0 }).value, 22.39);
}

#[test]
fn overtime_and_hourly_rate() {
    use payroll::formulas::{HourlyRateFormula, OvertimeInput, OvertimePayFormula, PayTermInput};
    // 10 overtime hours x 500/hour x 1.5 = 7,500
    assert_eq!(check(OvertimePayFormula, OvertimeInput { hourly_rate: 500.0, overtime_hours: 10.0, rate_multiplier: 1.5 }).value, 7_500.00);
    // 52,000 a year / 2,080 hours (52 x 40) = 25.00 an hour
    assert_eq!(check(HourlyRateFormula, PayTermInput { amount: 52_000.0, divisor: 2_080.0 }).value, 25.00);
}

// ==== insurance =======================================================================================================

#[test]
fn premium_build_up() {
    use insurance::formulas::{GrossWrittenPremiumFormula, GwpInput, PurePremiumFormula, PurePremiumInput};
    // pure premium = expected losses 500,000 / 1,000 exposures = 500
    assert_eq!(check(PurePremiumFormula, PurePremiumInput { expected_losses: 500_000.0, number_of_exposures: 1_000.0 }).value, 500.00);
    // gross premium = 500 / (1 - 25% expenses - 5% profit) = 500 / 0.70 = 714.29
    assert_eq!(check(GrossWrittenPremiumFormula, GwpInput { pure_premium: 500.0, expense_loading: 0.25, profit_margin: 0.05 }).value, 714.29);
}

#[test]
fn earned_and_unearned_premium_pro_rata() {
    use insurance::formulas::{EarnedPremiumFormula, PremiumPeriodInput, UnearnedPremiumFormula};
    // 1,200 annual premium, 73 of 365 days elapsed (1/5): earned 240, unearned 960
    let p = PremiumPeriodInput { total_premium: 1_200.0, elapsed_days: 73.0, total_days: 365.0 };
    assert_eq!(check(EarnedPremiumFormula, p.clone()).value, 240.00);
    assert_eq!(check(UnearnedPremiumFormula, p).value, 960.00);
}

#[test]
fn underwriting_result_and_expense_ratio() {
    use insurance::formulas::{ExpenseRatioFormula, ExpenseRatioInput, ProfitInput, UnderwritingProfitFormula};
    // expense ratio = 300 / 1,000 = 30%; underwriting profit = 1,000 - 650 - 300 = 50
    assert_eq!(check(ExpenseRatioFormula, ExpenseRatioInput { operating_expenses: 300.0, written_premium: 1_000.0 }).value, 30.00);
    assert_eq!(check(UnderwritingProfitFormula, ProfitInput { earned_premium: 1_000.0, incurred_losses: 650.0, expenses: 300.0 }).value, 50.00);
}

#[test]
fn reserving_ibnr_ldf_and_bornhuetter_ferguson() {
    use insurance::formulas::{
        BfInput, BornhuetterFergusonReserveFormula, IbnrInput, IncurredButNotReportedFormula, LdfInput,
        LossDevelopmentFactorFormula,
    };
    // IBNR = ultimate 1,000 - reported 700 = 300
    assert_eq!(check(IncurredButNotReportedFormula, IbnrInput { ultimate_loss: 1_000.0, reported_loss: 700.0 }).value, 300.00);
    // age-to-age factor = 1,500 / 1,200 = 1.25
    assert_eq!(check(LossDevelopmentFactorFormula, LdfInput { current_valuation: 1_500.0, previous_valuation: 1_200.0 }).value, 1.25);
    // BF reserve = expected ultimate 1,000 x (1 - 60% reported) = 400
    assert_eq!(check(BornhuetterFergusonReserveFormula, BfInput { reported_loss: 600.0, prior_ultimate_loss: 1_000.0, development_weight: 0.6 }).value, 400.00);
}

#[test]
fn excess_of_loss_reinsurance_split() {
    use insurance::formulas::{ReinsuranceInput, ReinsuranceRecoveryFormula, RetentionFormula};
    // 1.5m loss over a 1m retention: reinsurer pays 500,000, cedant keeps 1,000,000
    let big = ReinsuranceInput { gross_loss: 1_500_000.0, retention_limit: 1_000_000.0 };
    assert_eq!(check(ReinsuranceRecoveryFormula, big.clone()).value, 500_000.00);
    assert_eq!(check(RetentionFormula, big).value, 1_000_000.00);
    // a loss inside the retention is all kept
    let small = ReinsuranceInput { gross_loss: 400_000.0, retention_limit: 1_000_000.0 };
    assert_eq!(check(ReinsuranceRecoveryFormula, small.clone()).value, 0.00);
    assert_eq!(check(RetentionFormula, small).value, 400_000.00);
}

#[test]
fn coinsurance_penalty_and_no_claims_discount() {
    use insurance::formulas::{CoinsuranceClauseImpactFormula, CoinsuranceInput, DeductibleInput, NoClaimsDiscountFormula};
    // insured 60,000 of a required 80,000 (75%): a 40,000 loss pays 40,000 x 0.75 = 30,000
    assert_eq!(check(CoinsuranceClauseImpactFormula, CoinsuranceInput { loss_amount: 40_000.0, insurance_carried: 60_000.0, insurance_required: 80_000.0 }).value, 30_000.00);
    // 30% NCD on 1,000 = 700
    assert_eq!(check(NoClaimsDiscountFormula, DeductibleInput { base_premium: 1_000.0, savings_percentage: 0.30 }).value, 700.00);
}

#[test]
fn life_annuity_apv_and_mortality_rate() {
    use insurance::formulas::{ActuarialPresentValueAnnuityFormula, AnnuityInput, MortalityRateFormula, PurePremiumInput};
    // 1,000 a year in arrears while alive, 5%, survival 0.9 then 0.8:
    // 1,000 x 0.9 / 1.05 + 1,000 x 0.8 / 1.1025 = 857.1429 + 725.6236 = 1,582.77
    assert_eq!(check(ActuarialPresentValueAnnuityFormula, AnnuityInput { annuity_payment: 1_000.0, discount_rate: 0.05, survival_probabilities: vec![0.9, 0.8] }).value, 1_582.77);
    // 5 deaths per 1,000 lives = 5.00 per mille
    assert_eq!(check(MortalityRateFormula, PurePremiumInput { expected_losses: 5.0, number_of_exposures: 1_000.0 }).value, 5.00);
}

// ==== accounting ======================================================================================================

#[test]
fn depreciation_methods() {
    use accounting::formulas::{
        DecliningBalanceInput, DepreciationInput, DoubleDecliningBalanceFormula, ProductionDepreciationInput,
        StraightLineDepreciationFormula, UnitsOfProductionDepreciationFormula,
    };
    // straight line = (10,000 - 1,000) / 5 years = 1,800 a year
    assert_eq!(check(StraightLineDepreciationFormula, DepreciationInput { cost: 10_000.0, residual_value: 1_000.0, useful_life_years: 5.0 }).value, 1_800.00);
    // double declining, 5-year life (straight-line rate 20%): 2 x 20% x 10,000 book value = 4,000
    assert_eq!(check(DoubleDecliningBalanceFormula, DecliningBalanceInput { book_value: 10_000.0, depreciation_rate: 0.20 }).value, 4_000.00);
    // units of production = (10,000 - 1,000) / 90,000 units x 15,000 units this period = 1,500
    assert_eq!(check(UnitsOfProductionDepreciationFormula, ProductionDepreciationInput {
        cost: 10_000.0, residual_value: 1_000.0, total_estimated_units: 90_000.0, units_produced_period: 15_000.0 }).value, 1_500.00);
}

#[test]
fn break_even_and_cost_volume_profit() {
    use accounting::formulas::{
        BreakEvenRevenueFormula, BreakEvenRevenueInput, BreakEvenUnitsFormula, BreakEvenUnitsInput, CVPInput,
        ContributionInput, ContributionMarginRatioFormula, CostVolumeProfitAnalysisFormula,
    };
    // break-even units = fixed 10,000 / (price 50 - variable 30) = 500
    assert_eq!(check(BreakEvenUnitsFormula, BreakEvenUnitsInput { fixed_costs: 10_000.0, price_per_unit: 50.0, variable_cost_per_unit: 30.0 }).value, 500.00);
    // break-even revenue = 10,000 / CM ratio 0.40 = 25,000 (= 500 units x 50)
    assert_eq!(check(BreakEvenRevenueFormula, BreakEvenRevenueInput { fixed_costs: 10_000.0, contribution_margin_ratio: 0.40 }).value, 25_000.00);
    // CM ratio = (1,000 - 600) / 1,000 = 40%
    assert_eq!(check(ContributionMarginRatioFormula, ContributionInput { revenue: 1_000.0, variable_costs: 600.0 }).value, 40.00);
    // profit at 1,000 units = 1,000 x (50 - 30) - 10,000 = 10,000
    assert_eq!(check(CostVolumeProfitAnalysisFormula, CVPInput { units: 1_000.0, price_per_unit: 50.0, variable_cost_per_unit: 30.0, fixed_costs: 10_000.0 }).value, 10_000.00);
}

#[test]
fn absorption_cost_goodwill_impairment_and_deferred_revenue() {
    use accounting::formulas::{
        AbsorptionCostingUnitCostFormula, AbsorptionInput, DeferredRevenueInput, DeferredRevenueRecognitionFormula,
        GoodwillImpairmentTestFormula, GoodwillInput,
    };
    // unit cost = variable 10 + fixed overhead 50,000 / 10,000 units = 15
    assert_eq!(check(AbsorptionCostingUnitCostFormula, AbsorptionInput { variable_mfg_cost_per_unit: 10.0, fixed_mfg_overhead: 50_000.0, units_produced: 10_000.0 }).value, 15.00);
    // IAS 36: impairment = carrying 500 - recoverable 420 = 80; none when recoverable exceeds carrying
    assert_eq!(check(GoodwillImpairmentTestFormula, GoodwillInput { carrying_amount: 500.0, recoverable_amount: 420.0 }).value, 80.00);
    assert_eq!(check(GoodwillImpairmentTestFormula, GoodwillInput { carrying_amount: 500.0, recoverable_amount: 600.0 }).value, 0.00);
    // 12,000 annual contract, 3 of 12 months delivered: recognised 12,000 / 12 x 3 = 3,000
    assert_eq!(check(DeferredRevenueRecognitionFormula, DeferredRevenueInput { total_deferred_amount: 12_000.0, contract_duration_months: 12.0, months_elapsed: 3.0 }).value, 3_000.00);
}

#[test]
fn altman_z_prime_private_firm() {
    use accounting::formulas::{AltmanZScorePrivateFormula, AltmanZScorePrivateInput};
    // Z' = 0.717 X1 + 0.847 X2 + 3.107 X3 + 0.420 X4 + 0.998 X5, total assets 1,000
    // X1 0.10, X2 0.20, X3 0.15, X4 = book equity 500 / liabilities 400 = 1.25, X5 1.0
    // = 0.0717 + 0.1694 + 0.46605 + 0.525 + 0.998 = 2.23015 -> 2.23
    let out = check(AltmanZScorePrivateFormula, AltmanZScorePrivateInput {
        working_capital: 100.0, retained_earnings: 200.0, ebit: 150.0, book_value_equity: 500.0,
        total_liabilities: 400.0, sales: 1_000.0, total_assets: 1_000.0 });
    assert_eq!(out.value, 2.23);
}

#[test]
fn leverage_dupont_and_coverage() {
    use accounting::formulas::{
        AssetCoverageRatioFormula, AssetCoverageRatioInput, DefensiveIntervalRatioFormula, DefensiveIntervalRatioInput,
        DupontThreeStepRoeFormula, DupontThreeStepRoeInput, EquityMultiplierFormula, EquityMultiplierInput,
    };
    // equity multiplier = assets 1,000 / equity 400 = 2.5
    assert_eq!(check(EquityMultiplierFormula, EquityMultiplierInput { total_assets: 1_000.0, total_equity: 400.0 }).value, 2.50);
    // DuPont ROE = margin 10% x turnover 1.2 x multiplier 2.5 = 0.30
    assert_eq!(check(DupontThreeStepRoeFormula, DupontThreeStepRoeInput { net_profit_margin: 0.10, asset_turnover: 1.2, equity_multiplier: 2.5 }).value, 0.30);
    // defensive interval = (50,000 + 30,000 + 20,000) / (365,000 / 365 per day) = 100,000 / 1,000 = 100 days
    assert_eq!(check(DefensiveIntervalRatioFormula, DefensiveIntervalRatioInput {
        cash: 50_000.0, marketable_securities: 30_000.0, receivables: 20_000.0, annual_operating_expenses: 365_000.0 }).value, 100.00);
    // asset coverage = [(1,000 - 100 intangibles) - (300 current liabilities - 50 short-term debt)] / debt 500 = 650/500 = 1.30
    assert_eq!(check(AssetCoverageRatioFormula, AssetCoverageRatioInput {
        total_assets: 1_000.0, intangible_assets: 100.0, current_liabilities: 300.0, short_term_debt: 50.0, total_debt: 500.0 }).value, 1.30);
}

// ==== treasury ========================================================================================================

#[test]
fn working_capital_days_and_cash_conversion_cycle() {
    use treasury::formulas::{CccFormula, CccInput, DioFormula, DioInput, DpoFormula, DpoInput, DsoFormula, DsoInput};
    // DSO = 50,000 / 365,000 x 365 = 50 days; DPO = 30,000 / 219,000 x 365 = 50; DIO = 40,000 / 292,000 x 365 = 50
    assert_eq!(check(DsoFormula, DsoInput { accounts_receivable: 50_000.0, total_credit_sales: 365_000.0, period_days: 365 }).dso_days, 50.00);
    assert_eq!(check(DpoFormula, DpoInput { accounts_payable: 30_000.0, cost_of_goods_sold: 219_000.0, period_days: 365 }).dpo_days, 50.00);
    assert_eq!(check(DioFormula, DioInput { average_inventory: 40_000.0, cost_of_goods_sold: 292_000.0, period_days: 365 }).dio_days, 50.00);
    // CCC = DIO 60 + DSO 45 - DPO 30 = 75 days
    assert_eq!(check(CccFormula, CccInput { dio: 60.0, dso: 45.0, dpo: 30.0 }).ccc_days, 75.00);
}

#[test]
fn cost_of_capital() {
    use treasury::formulas::{
        CostOfDebtFormula, CostOfDebtInput, CostOfEquityCapmFormula, CostOfEquityCapmInput, WaccFormula, WaccInput,
    };
    // WACC = 60% x 12% + 40% x 8% x (1 - 30%) = 7.2% + 2.24% = 9.44%
    assert_eq!(check(WaccFormula, WaccInput { equity_value: 600.0, debt_value: 400.0, cost_of_equity: 0.12, cost_of_debt: 0.08, tax_rate: 0.30 }).wacc_pct, 9.44);
    // CAPM = 3% + 1.2 x (10% - 3%) = 11.4%
    assert_eq!(check(CostOfEquityCapmFormula, CostOfEquityCapmInput { risk_free_rate_pct: 3.0, beta: 1.2, market_return_pct: 10.0 }).cost_of_equity_pct, 11.40);
    // cost of debt = 80 / 1,000 = 8% pre-tax, 8% x (1 - 30%) = 5.6% after tax
    let kd = check(CostOfDebtFormula, CostOfDebtInput { interest_expense: 80.0, total_debt: 1_000.0, tax_rate: 0.30 });
    assert_eq!((kd.pre_tax_cost_pct, kd.post_tax_cost_pct), (8.00, 5.60));
}

#[test]
fn treasury_bill_yields() {
    use treasury::formulas::{TbillDiscountYieldFormula, TbillDiscountYieldInput, TbillInvestmentYieldFormula, TbillInvestmentYieldInput};
    // bought at 98,000, pays 100,000 in 180 days.
    // bank discount yield = 2,000 / 100,000 x 360/180 = 4.00%
    assert_eq!(check(TbillDiscountYieldFormula, TbillDiscountYieldInput { purchase_price: 98_000.0, face_value: 100_000.0, days_to_maturity: 180 }).discount_yield_pct, 4.00);
    // investment (coupon-equivalent) yield = 2,000 / 98,000 x 365/180 = 4.1383% -> 4.14
    assert_eq!(check(TbillInvestmentYieldFormula, TbillInvestmentYieldInput { purchase_price: 98_000.0, face_value: 100_000.0, days_to_maturity: 180 }).investment_yield_pct, 4.14);
}

#[test]
fn free_cash_flow_to_firm_and_equity() {
    use treasury::formulas::{FcfeFormula, FcfeInput, FcffFormula, FcffInput};
    // FCFF = EBIT 1,000 x (1 - 30%) + D&A 200 - capex 300 - increase in WC 50 = 700 + 200 - 300 - 50 = 550
    assert_eq!(check(FcffFormula, FcffInput { ebit: 1_000.0, tax_rate: 0.30, depreciation_amortization: 200.0, capital_expenditures: 300.0, working_capital_change: 50.0 }).fcff, 550.00);
    // FCFE = NI 500 + D&A 100 - WC 20 - capex 150 + net borrowing 50 = 480
    assert_eq!(check(FcfeFormula, FcfeInput { net_income: 500.0, depreciation_amortization: 100.0, working_capital_change: 20.0, capital_expenditures: 150.0, net_borrowing: 50.0 }).fcfe, 480.00);
}

#[test]
fn semiannual_bond_duration_and_convexity() {
    use treasury::formulas::{
        BondConvexityFormula, BondConvexityInput, MacaulayDurationFormula, MacaulayDurationInput, ModifiedDurationFormula,
        ModifiedDurationInput,
    };
    // 3-year 6% semiannual bond (face 100) at an 8% yield: 6 periods, coupon 3, y = 4% a period. Price 94.7579.
    // Macaulay (years) = sum (t/2) x CF_t/1.04^t / price = 263.7175 / 94.7579 = 2.78306 -> 2.78
    let mac = check(MacaulayDurationFormula, MacaulayDurationInput { face_value: 100.0, coupon_rate_pct: 6.0, yield_to_maturity_pct: 8.0, years_to_maturity: 3, frequency: 2 });
    assert_eq!(mac.duration_years, 2.78);
    // modified = 2.783061 / 1.04 = 2.67602 -> 2.68
    let md = check(ModifiedDurationFormula, ModifiedDurationInput { macaulay_duration: 2.783061, yield_to_maturity_pct: 8.0, frequency: 2 });
    assert_eq!(md.modified_duration, 2.68);
    // convexity (years^2) = sum t(t+1) CF_t/1.04^t / (price x 2^2 x 1.04^2) = 8.7779 -> 8.78
    let cx = check(BondConvexityFormula, BondConvexityInput { face_value: 100.0, coupon_rate_pct: 6.0, yield_to_maturity_pct: 8.0, years_to_maturity: 3, frequency: 2 });
    assert_eq!(cx.convexity, 8.78);
}

#[test]
fn weighted_average_maturity_burn_and_runway() {
    use treasury::formulas::{NetBurnRateFormula, NetBurnRateInput, SimpleRunwayFormula, SimpleRunwayInput, WamFormula, WamInput};
    // WAM = (100 x 30 + 300 x 90) / 400 = 30,000 / 400 = 75 days
    assert_eq!(check(WamFormula, WamInput { balances: vec![100.0, 300.0], days_to_maturity: vec![30, 90] }).wam_days, 75.00);
    // net burn = (50,000 spent - 20,000 revenue) / 3 months = 10,000 a month; runway = 120,000 / 10,000 = 12 months
    assert_eq!(check(NetBurnRateFormula, NetBurnRateInput { total_expenditures: 50_000.0, total_revenues: 20_000.0, period_months: 3.0 }).monthly_net_burn, 10_000.00);
    assert_eq!(check(SimpleRunwayFormula, SimpleRunwayInput { cash_balance: 120_000.0, monthly_burn: 10_000.0 }).runway_months, 12.00);
}

// ==== pensions ========================================================================================================

#[test]
fn defined_benefit_and_defined_contribution() {
    use pensions::formulas::{DbPensionInput, DcProjectedInput, DefinedBenefitAnnualPensionFormula, DefinedContributionProjectedValueFormula};
    // DB: final salary 1,200,000 x 1/60 accrual x 30 years = 600,000 a year
    assert_eq!(check(DefinedBenefitAnnualPensionFormula, DbPensionInput { final_salary: 1_200_000.0, accrual_rate: 1.0 / 60.0, years_of_service: 30.0 }).value, 600_000.00);
    // DC: 10,000 x 1.05^10 = 16,288.95, plus 1,000 a year at year-end: 1,000 x sum_{k=0..9} 1.05^k = 12,577.89
    // total 28,866.84
    assert_eq!(check(DefinedContributionProjectedValueFormula, DcProjectedInput { initial_balance: 10_000.0, annual_contribution: 1_000.0, expected_return: 0.05, years: 10.0 }).value, 28_866.84);
}

#[test]
fn funding_ratio_and_deficit() {
    use pensions::formulas::{FundingRatioInput, PensionFundingRatioFormula, PensionGapFormula};
    // assets 900 / liabilities 1,000 = 90% funded; deficit 100; a surplus scheme has no gap
    let under = FundingRatioInput { plan_assets: 900.0, pv_of_liabilities: 1_000.0 };
    assert_eq!(check(PensionFundingRatioFormula, under.clone()).value, 90.00);
    assert_eq!(check(PensionGapFormula, under).value, 100.00);
    assert_eq!(check(PensionGapFormula, FundingRatioInput { plan_assets: 1_100.0, pv_of_liabilities: 1_000.0 }).value, 0.00);
}

#[test]
fn annuity_payout_purchase_cost_and_lump_sum_comparison() {
    use pensions::formulas::{AnnuityPayoutFormula, AnnuityPayoutInput, AnnuityPurchaseCostFormula, CompareAnnuityInput, LumpSumVsAnnuityFormula};
    // annuity factor at 5% for 10 years = sum_{t=1..10} 1/1.05^t = 7.721735
    // payout from 100,000 = 100,000 / 7.721735 = 12,950.46
    assert_eq!(check(AnnuityPayoutFormula, AnnuityPayoutInput { lump_sum: 100_000.0, discount_rate: 0.05, years: 10.0 }).value, 12_950.46);
    // cost of 10,000 a year = 10,000 x 7.721735 = 77,217.35
    assert_eq!(check(AnnuityPurchaseCostFormula, AnnuityPayoutInput { lump_sum: 10_000.0, discount_rate: 0.05, years: 10.0 }).value, 77_217.35);
    // annuity worth 77,217.35 vs a 70,000 lump sum: annuity better by 7,217.35
    assert_eq!(check(LumpSumVsAnnuityFormula, CompareAnnuityInput { lump_sum_offer: 70_000.0, annual_annuity: 10_000.0, discount_rate: 0.05, expected_years: 10.0 }).value, 7_217.35);
}

#[test]
fn indexation_match_early_retirement_and_withdrawal() {
    use pensions::formulas::{
        EarlyRetirementInput, EarlyRetirementPenaltyFormula, EmployerPensionMatchValueFormula, IndexationInput,
        PensionIndexationFormula, PensionMatchInput, SafeWithdrawalRateSimulationFormula, SwrInput,
    };
    // CPI 5% capped at 3%: 1,000 x 1.03 = 1,030
    assert_eq!(check(PensionIndexationFormula, IndexationInput { current_payment: 1_000.0, cpi_increase_rate: 0.05, cap_limit: 0.03 }).value, 1_030.00);
    // 50% match on 5,000 = 2,500, capped at 3% of 100,000 = 3,000 -> 2,500
    assert_eq!(check(EmployerPensionMatchValueFormula, PensionMatchInput { employee_contribution: 5_000.0, match_rate: 0.5, limit_as_percentage_salary: 0.03, employee_salary: 100_000.0 }).value, 2_500.00);
    // retiring 3 years early at 5% a year: 1,000 x (1 - 0.15) = 850
    assert_eq!(check(EarlyRetirementPenaltyFormula, EarlyRetirementInput { base_pension: 1_000.0, years_early: 3.0, annual_penalty_rate: 0.05 }).value, 850.00);
    // 4% rule: 1,000,000 x 4% = 40,000 first-year withdrawal
    assert_eq!(check(SafeWithdrawalRateSimulationFormula, SwrInput { portfolio_value: 1_000_000.0, withdrawal_rate: 0.04, inflation_rate: 0.03 }).value, 40_000.00);
}

// ==== microfinance / SACCO ============================================================================================

#[test]
fn sacco_dividend_and_eligibility() {
    use microfinance::formulas::{EligibilityScoreInput, LoanEligibilityScoreFormula, SaccoDividendInput, SaccoDividendPerShareFormula};
    // surplus 1,000,000 over 50,000 shares = 20 a share; a member with 1,000 shares gets 20,000
    assert_eq!(check(SaccoDividendPerShareFormula, SaccoDividendInput { net_surplus: 1_000_000.0, total_shares: 50_000.0, member_shares: 1_000.0 }).value, 20_000.00);
    // 80 x 0.4 + 90 x 0.4 + 70 x 0.2 = 32 + 36 + 14 = 82
    assert_eq!(check(LoanEligibilityScoreFormula, EligibilityScoreInput { savings_history_score: 80.0, repayment_history_score: 90.0, guarantor_score: 70.0 }).value, 82.00);
}

#[test]
fn village_bank_instalment_and_flat_rate_conversion() {
    use microfinance::formulas::{EffectiveRateInput, MicrofinanceFlatRateEffectiveFormula, VillageBankWeeklyPaymentFormula, WeeklyPaymentInput};
    // (10,000 principal + 1,200 flat interest) / 16 weeks = 700 a week
    assert_eq!(check(VillageBankWeeklyPaymentFormula, WeeklyPaymentInput { principal: 10_000.0, interest_flat: 1_200.0, weeks: 16.0 }).value, 700.00);
    // flat 12% over 12 instalments: the textbook approximation 2 n r / (n + 1) = 2 x 12 x 0.12 / 13 = 0.2215385.
    // Fixed (queue F-3): this decimal rate was rounded to 0.22.
    assert_eq!(check(MicrofinanceFlatRateEffectiveFormula, EffectiveRateInput { flat_rate: 0.12, payments: 12.0 }).value, 0.221538);
}

#[test]
fn loan_cycle_graduation_and_self_sufficiency() {
    use microfinance::formulas::{GraduationInput, LoanCycleGraduationFormula, SaccoFinancialSelfSufficiencyFormula, SaccoFssInput};
    // third loan cycle: 10,000 x 1.5^(3-1) = 22,500
    assert_eq!(check(LoanCycleGraduationFormula, GraduationInput { loan_cycle: 3.0, base_amount: 10_000.0, multiplier: 1.5 }).value, 22_500.00);
    // FSS = revenue 1,200 / (expenses 900 + inflation adjustment 100) = 120%
    assert_eq!(check(SaccoFinancialSelfSufficiencyFormula, SaccoFssInput { revenue: 1_200.0, expenses: 900.0, inflation_adjustment: 100.0 }).value, 120.00);
}

// ==== real estate =====================================================================================================

#[test]
fn rental_yields_and_cap_rate() {
    use real_estate::formulas::{CapitalisationRateFormula, NetYieldInput, PropertyGrossRentalYieldFormula, PropertyNetRentalYieldFormula, YieldInput};
    // gross yield = 12,000 / 200,000 = 6%; net = (12,000 - 3,000) / 200,000 = 4.5%
    assert_eq!(check(PropertyGrossRentalYieldFormula, YieldInput { annual_rent: 12_000.0, property_value: 200_000.0 }).value, 6.00);
    assert_eq!(check(PropertyNetRentalYieldFormula, NetYieldInput { annual_rent: 12_000.0, annual_expenses: 3_000.0, property_value: 200_000.0 }).value, 4.50);
    // cap rate = NOI 9,000 / value 150,000 = 6% (the input struct's `annual_rent` field carries NOI here)
    assert_eq!(check(CapitalisationRateFormula, YieldInput { annual_rent: 9_000.0, property_value: 150_000.0 }).value, 6.00);
}

#[test]
fn mortgage_payment_noi_and_monthly_cash_flow() {
    use real_estate::formulas::{
        CommercialPropertyNoiFormula, MortgageInput, MortgageMonthlyPaymentFormula, NoiInput, RentalCashFlowInput,
        RentalCashFlowMonthlyFormula,
    };
    // 200,000 over 30 years at 6% (0.5%/month): 200,000 / sum_{t=1..360} 1/1.005^t = 200,000 / 166.7916 = 1,199.10
    assert_eq!(check(MortgageMonthlyPaymentFormula, MortgageInput { principal: 200_000.0, annual_rate: 0.06, years: 30.0 }).value, 1_199.10);
    // NOI = 100,000 x (1 - 5% vacancy) - 35,000 opex = 95,000 - 35,000 = 60,000
    assert_eq!(check(CommercialPropertyNoiFormula, NoiInput { gross_rent: 100_000.0, vacancy_allowance_pct: 0.05, operating_expenses: 35_000.0 }).value, 60_000.00);
    // 2,000 rent - (1,200 mortgage + 100 insurance + 150 maintenance + 200 management) = 350
    assert_eq!(check(RentalCashFlowMonthlyFormula, RentalCashFlowInput { gross_rent: 2_000.0, mortgage_payment: 1_200.0, insurance: 100.0, maintenance: 150.0, management_fee: 200.0 }).value, 350.00);
}

#[test]
fn residual_land_value_sales_comparison_and_rent_vs_buy() {
    use real_estate::formulas::{
        AppraisalInput, PropertyDevelopmentAppraisalFormula, PropertyValueSalesComparisonFormula, RentBuyInput,
        RentVsBuyNpvFormula, SalesComparisonInput,
    };
    // residual land value = GDV 1,000,000 - build 600,000 - 20% x 1,000,000 profit = 200,000
    assert_eq!(check(PropertyDevelopmentAppraisalFormula, AppraisalInput { gross_development_value: 1_000_000.0, total_construction_costs: 600_000.0, developer_margin_pct: 0.20 }).value, 200_000.00);
    // comparable 300,000 + 10,000 (extra bedroom) - 5,000 (no garage) = 305,000
    assert_eq!(check(PropertyValueSalesComparisonFormula, SalesComparisonInput { base_comparable_value: 300_000.0, adjustments: vec![10_000.0, -5_000.0] }).value, 305_000.00);
    // PV of 12,000 a year rent for 10 years at 5% = 12,000 x 7.721735 = 92,660.82; 200,000 - 92,660.82 = 107,339.18
    assert_eq!(check(RentVsBuyNpvFormula, RentBuyInput { rent_monthly: 1_000.0, buy_price: 200_000.0, cost_of_capital: 0.05, years: 10.0 }).value, 107_339.18);
}
