// F-3 (continued): known-value tests for the sector libraries that had none, one or two textbook formulas from each.
//
// As in known_values_money.rs, every expected figure is worked from the definition (in the comment beside it), never
// copied from the code's output, and compared after the crate's rounding: 2 decimals, or 6 for decimal rates.
#![allow(clippy::unwrap_used)]

use fee::formulas;
use fee::Formula;

fn check<F: Formula>(f: F, input: F::Input) -> F::Output {
    f.validate(&input).unwrap();
    f.compute(&input).unwrap()
}

#[test]
fn feed_conversion_and_debt_cover() {
    use formulas::agriculture::formulas::{FarmDebtCoverageRatioFormula, FarmDebtCoverageRatioInput, FeedConversionFormula, FeedConversionInput};
    // 1,800 kg of feed for 1,000 kg of gain
    assert_eq!(check(FeedConversionFormula, FeedConversionInput { total_feed_consumed_kg: 1_800.0, total_weight_gain_kg: 1_000.0 }).feed_conversion_ratio, 1.8);
    // (500,000 + 100,000) / 400,000
    assert_eq!(check(FarmDebtCoverageRatioFormula, FarmDebtCoverageRatioInput { net_farm_income: 500_000.0, interest_paid: 100_000.0, total_debt_service: 400_000.0 }).dscr, 1.5);
}

#[test]
fn entropy_and_f1() {
    use formulas::ai_data_science::formulas::{ConfMatrixInput, F1ScoreMetricFormula, InformationEntropyFormula, ProbabilitiesInput};
    // four equally likely outcomes need 2 bits
    assert_eq!(check(InformationEntropyFormula, ProbabilitiesInput { probabilities: vec![0.25; 4] }).value, 2.0);
    // precision 70/90, recall 70/80; harmonic mean = 140/170
    assert_eq!(check(F1ScoreMetricFormula, ConfMatrixInput { true_positives: 70.0, false_positives: 20.0, false_negatives: 10.0 }).value, 0.823529);
}

#[test]
fn black_scholes_and_drawdown() {
    use formulas::alt_investments::formulas::{AltStandardInput, BlackScholesCallPriceFormula, BlackScholesInput, MaximumDrawdownFormula};
    // Hull's worked example: S 42, K 40, r 10%, sigma 20%, six months -> 4.76
    assert_eq!(check(BlackScholesCallPriceFormula, BlackScholesInput { stock_price: 42.0, strike_price: 40.0, risk_free_rate: 0.10, time_to_expiry_years: 0.5, volatility: 0.2 }).value, 4.76);
    // peak 120, trough 90: 30/120
    assert_eq!(check(MaximumDrawdownFormula, AltStandardInput { factor_a: 120.0, factor_b: 90.0 }).value, 25.0);
}

#[test]
fn concentration_and_two_asset_risk() {
    use formulas::asset_management::formulas::{HhiFormula, HhiInput, PortfolioVarianceFormula, PortfolioVarianceInput, PortfolioVolatilityFormula, PortfolioVolatilityInput};
    // 50^2 + 30^2 + 20^2
    assert_eq!(check(HhiFormula, HhiInput { sector_values: vec![50.0, 30.0, 20.0] }).hhi, 3_800.0);
    // in squared percent: 12^2 + 4^2 + 2 x 0.3 x 12 x 4 = 144 + 16 + 28.8
    assert_eq!(check(PortfolioVarianceFormula, PortfolioVarianceInput { w1_pct: 60.0, w2_pct: 40.0, vol1_pct: 20.0, vol2_pct: 10.0, correlation: 0.3 }).variance_pct_sq, 188.8);
    // sqrt(188.8), so the two formulas agree
    assert_eq!(check(PortfolioVolatilityFormula, PortfolioVolatilityInput { variance_pct_sq: 188.8 }).volatility_pct, 13.74);
}

#[test]
fn expected_credit_loss_and_lcr() {
    use formulas::banking_risk::formulas::{EclFormula, EclInput, LcrFormula, LcrInput};
    // 2% x 45% x 1,000,000
    assert_eq!(check(EclFormula, EclInput { probability_of_default_pct: 2.0, loss_given_default_pct: 45.0, exposure_at_default: 1_000_000.0 }).expected_credit_loss, 9_000.0);
    // 120 / 100
    assert_eq!(check(LcrFormula, LcrInput { high_quality_liquid_assets: 120.0, net_cash_outflows_30d: 100.0 }).lcr_pct, 120.0);
}

#[test]
fn prospect_value_and_hyperbolic_discount() {
    use formulas::behavioral_finance::formulas::{HyperbolicDiscountingFormula, HyperbolicDiscountingInput, ProspectValueFormula, ProspectValueInput};
    // Tversky-Kahneman parameters: -2.25 x 100^0.88 = -2.25 x 57.544
    assert_eq!(check(ProspectValueFormula, ProspectValueInput { outcome_x: -100.0, alpha: 0.88, beta: 0.88, lambda: 2.25 }).subjective_value, -129.47);
    // 1 / (1 + 0.1 x 10)
    assert_eq!(check(HyperbolicDiscountingFormula, HyperbolicDiscountingInput { delay_periods: 10.0, discount_rate_k: 0.1 }).discount_factor, 0.5);
}

#[test]
fn carbon_tax_and_border_levy() {
    use formulas::carbon_esg::formulas::{CarbonTaxFormula, CarbonTaxInput, CbamTariffFormula, CbamTariffInput};
    // (1,000 - 200) t x 50
    assert_eq!(check(CarbonTaxFormula, CarbonTaxInput { total_emissions_tons: 1_000.0, carbon_tax_rate_per_ton: 50.0, free_allocations_allowance: 200.0 }).tax_liability, 40_000.0);
    // 400 t x (80 - 30)
    assert_eq!(check(CbamTariffFormula, CbamTariffInput { imported_embedded_emissions: 500.0, benchmark_free_allowance: 100.0, domestic_carbon_price: 80.0, origin_country_carbon_price: 30.0 }).cbam_tariff_due, 20_000.0);
}

#[test]
fn crack_spread() {
    use formulas::commodities::formulas::{CommodityCrackSpread321Formula, CrackSpreadInput};
    // (2 x 90 + 95 - 3 x 70) / 3 = 65 / 3
    assert_eq!(check(CommodityCrackSpread321Formula, CrackSpreadInput { crude_oil_price: 70.0, gasoline_price: 90.0, heating_oil_price: 95.0 }).value, 21.67);
}

#[test]
fn wallet_ltv_to_cac() {
    use formulas::composite_scores::formulas::{CompositeStandardInput, DigitalWalletCustomerLtvToCacRatioFormula};
    // 300 / 100
    assert_eq!(check(DigitalWalletCustomerLtvToCacRatioFormula, CompositeStandardInput { factor_a: 300.0, factor_b: 100.0, factor_c: 1.0, factor_d: 1.0 }).value, 3.0);
}

#[test]
fn impermanent_loss_and_constant_product_swap() {
    use formulas::crypto::formulas::{AmmSwapFormula, AmmSwapInput, ImpermanentLossFormula, ImpermanentLossInput};
    // price x4: pool worth 2 x 2 against 1 + 4 held = 4/5
    assert_eq!(check(ImpermanentLossFormula, ImpermanentLossInput { price_ratio_change: 4.0 }).impermanent_loss_pct, -20.0);
    // 99.7 in after the fee; 1,000 - 1,000,000 / 1,099.7
    assert_eq!(check(AmmSwapFormula, AmmSwapInput { reserve_x: 1_000.0, reserve_y: 1_000.0, amount_in_x: 100.0, fee_pct: 0.3 }).amount_out_y, 90.661089);
}

#[test]
fn emergency_fund_and_monthly_saving() {
    use formulas::fin_planning::formulas::{EmergencyFundTargetFormula, FinancialGoalMonthlySavingFormula, GoalSinkInput, SimpleAdvisoryInput};
    // six months of 50,000
    assert_eq!(check(EmergencyFundTargetFormula, SimpleAdvisoryInput { base_value: 50_000.0, rate_or_multiplier: 6.0 }).value, 300_000.0);
    // 1% a month: sum of 1.01^k for k = 0..11 is 12.682503; 100,000 / 12.682503
    assert_eq!(check(FinancialGoalMonthlySavingFormula, GoalSinkInput { target_value: 100_000.0, pv_starting_balance: 0.0, annual_return: 0.12, years: 1.0 }).value, 7_884.88);
}

#[test]
fn digital_loan_apr_and_ltv_to_cac() {
    use formulas::fintech::formulas::{DigitalAprInput, DigitalLendingAprFormula, LtvToCacRatioFormula, RiskScoreInput};
    // costs 250 + 1,500 = 17.5% over a quarter, x 4
    assert_eq!(check(DigitalLendingAprFormula, DigitalAprInput { loan_amount: 10_000.0, upfront_processing_fee: 250.0, interest_rate_monthly: 0.05, term_months: 3 }).value, 0.7);
    // 300 / 100
    assert_eq!(check(LtvToCacRatioFormula, RiskScoreInput { factor_a: 300.0, factor_b: 100.0 }).value, 3.0);
}

#[test]
fn suspicious_share_and_ponzi_ratio() {
    use formulas::forensics::formulas::{ForensicsStandardInput, PonziGrowthRatioFormula, SuspiciousActivityRatioFormula};
    // 5 in 1,000, in percent
    assert_eq!(check(SuspiciousActivityRatioFormula, ForensicsStandardInput { factor_a: 5.0, factor_b: 1_000.0 }).value, 0.5);
    // 150 / 100
    assert_eq!(check(PonziGrowthRatioFormula, ForensicsStandardInput { factor_a: 150.0, factor_b: 100.0 }).value, 1.5);
}

#[test]
fn forward_and_cross_rates_keep_their_precision() {
    use formulas::forex_ext::formulas::{CrossRateInput, ForexCrossRateFormula, ForexForwardRateIrParityFormula, IrParityInput};
    // 129.5 x 1.025 / 1.0125
    assert_eq!(check(ForexForwardRateIrParityFormula, IrParityInput { spot_rate: 129.5, interest_rate_domestic: 0.10, interest_rate_foreign: 0.05, days: 90.0 }).value, 131.098765);
    // one shilling in dollars at 129.5; two decimals would say 0.01
    assert_eq!(check(ForexCrossRateFormula, CrossRateInput { base_to_currency_a: 129.5, base_to_currency_b: 1.0 }).value, 0.007722);
}

#[test]
fn primary_balance_and_buoyancy() {
    use formulas::gov_finance::formulas::{BuoyancyInput, PrimaryBalanceFormula, PrimaryBalanceInput, TaxBuoyancyFormula};
    // 2,500 - 2,800
    assert_eq!(check(PrimaryBalanceFormula, PrimaryBalanceInput { revenue: 2_500.0, expenditure_excluding_interest: 2_800.0 }).value, -300.0);
    // 12 / 10
    assert_eq!(check(TaxBuoyancyFormula, BuoyancyInput { tax_growth_pct: 12.0, gdp_growth_pct: 10.0 }).value, 1.2);
}

#[test]
fn medical_loss_ratio_and_patient_share() {
    use formulas::healthcare::formulas::{MedicalLossRatioFormula, MedicalLossRatioInput, PatientResponsibilityFormula, PatientResponsibilityInput};
    // (80 + 5) / 100
    assert_eq!(check(MedicalLossRatioFormula, MedicalLossRatioInput { claims_paid: 80.0, quality_improvement_expenses: 5.0, premium_revenue: 100.0 }).medical_loss_ratio_pct, 85.0);
    // 200 deductible + 20% of 800 + 20 copay
    assert_eq!(check(PatientResponsibilityFormula, PatientResponsibilityInput { allowed_amount: 1_000.0, copay_fee: 20.0, coinsurance_rate_pct: 20.0, deductible_remaining: 200.0, individual_max_out_of_pocket: 5_000.0, accrued_out_of_pocket_to_date: 0.0 }).total_patient_responsibility, 380.0);
}

#[test]
fn murabaha_and_zakat() {
    use formulas::islamic_finance::formulas::{CostPlusInput, MurabahaCostPlusPriceFormula, ZakatInput, ZakatOnSavingsFormula};
    // 100,000 + 15%
    assert_eq!(check(MurabahaCostPlusPriceFormula, CostPlusInput { cost: 100_000.0, profit_margin_percentage: 0.15 }).value, 115_000.0);
    // 2.5% once above the nisab
    assert_eq!(check(ZakatOnSavingsFormula, ZakatInput { assets_or_holdings: 1_000_000.0, nisab_value: 800_000.0 }).value, 25_000.0);
    // nothing below it
    assert_eq!(check(ZakatOnSavingsFormula, ZakatInput { assets_or_holdings: 700_000.0, nisab_value: 800_000.0 }).value, 0.0);
}

#[test]
fn ifrs16_liability() {
    use formulas::leasing::formulas::{Ifrs16Input, Ifrs16LeaseLiabilityFormula};
    // 100,000 x sum of 1/1.01^t for t = 1..12 = 100,000 x 11.2550775
    assert_eq!(check(Ifrs16LeaseLiabilityFormula, Ifrs16Input { periodic_payment: 100_000.0, discount_rate: 0.12, remaining_periods: 12.0, initial_direct_costs: 0.0 }).value, 1_125_507.75);
}

#[test]
fn goodwill_and_terminal_value() {
    use formulas::m_and_a::formulas::{GoodwillCreatedFormula, MaStandardInput, TerminalGrowthInput, TerminalValueGordonMaFormula};
    // price 500 less net assets 380
    assert_eq!(check(GoodwillCreatedFormula, MaStandardInput { factor_a: 500.0, factor_b: 380.0 }).value, 120.0);
    // 103 / 0.07
    assert_eq!(check(TerminalValueGordonMaFormula, TerminalGrowthInput { final_year_fcf: 100.0, terminal_growth_rate: 0.03, discount_rate: 0.10 }).value, 1_471.43);
}

#[test]
fn taylor_rule_and_fisher() {
    use formulas::macroeconomics::formulas::{MacroStandardInput, RealInterestRateFisherFormula, TaylorRuleInput, TaylorRuleInterestRateFormula};
    // 2% + 4% + half of 2% + half of 1%
    assert_eq!(check(TaylorRuleInterestRateFormula, TaylorRuleInput { neutral_rate: 0.02, inflation_rate: 0.04, target_inflation: 0.02, output_gap: 0.01 }).value, 0.075);
    // 1.10 / 1.06 - 1
    assert_eq!(check(RealInterestRateFisherFormula, MacroStandardInput { factor_a: 0.10, factor_b: 0.06 }).value, 0.037736);
}

#[test]
fn revpar_and_cpm() {
    use formulas::niche_sectors::formulas::{HospitalityRevparFormula, MediaCostPerThousandImpressionsFormula, NicheStandardInput};
    // room revenue over 150 available rooms
    assert_eq!(check(HospitalityRevparFormula, NicheStandardInput { factor_a: 900_000.0, factor_b: 150.0 }).value, 6_000.0);
    // 500 / 250 thousands
    assert_eq!(check(MediaCostPerThousandImpressionsFormula, NicheStandardInput { factor_a: 500.0, factor_b: 250_000.0 }).value, 2.0);
}

#[test]
fn reserves_and_sroi() {
    use formulas::non_profit::formulas::{NgoMonthsUnrestrictedLiquidReservesFormula, RatioInput, SocialReturnOnInvestmentSroiFormula};
    // 600 at 100 a month
    assert_eq!(check(NgoMonthsUnrestrictedLiquidReservesFormula, RatioInput { part: 600.0, total: 100.0 }).value, 6.0);
    // (400 - 100) / 100 in percent
    assert_eq!(check(SocialReturnOnInvestmentSroiFormula, RatioInput { part: 400.0, total: 100.0 }).value, 300.0);
}

#[test]
fn merchant_fee_and_settlement() {
    use formulas::payment_systems::formulas::{MdrFormula, MdrInput, NetSettlementFormula, NetSettlementInput};
    // fee 250 + 10
    assert_eq!(check(MdrFormula, MdrInput { transaction_amount: 10_000.0, mdr_rate_pct: 2.5, mdr_flat: 10.0 }).net_payout, 9_740.0);
    // 100,000 - 10,500 + 3,000
    assert_eq!(check(NetSettlementFormula, NetSettlementInput { gross_sales: 100_000.0, refunds: 2_000.0, chargebacks: 1_000.0, processing_fees: 2_500.0, reserve_withheld: 5_000.0, reserve_released: 3_000.0 }).net_settlement_amount, 92_500.0);
}

#[test]
fn expected_loss_and_residual_risk() {
    use formulas::risk_management::formulas::{ExpectedOperationalLossFormula, ResidualRiskInput, ResidualRiskScoreFormula, RiskScoreInput};
    // 5% x 200,000
    assert_eq!(check(ExpectedOperationalLossFormula, RiskScoreInput { factor_a: 0.05, factor_b: 200_000.0 }).value, 10_000.0);
    // 40% of 20 is left
    assert_eq!(check(ResidualRiskScoreFormula, ResidualRiskInput { inherent_risk_score: 20.0, control_effectiveness: 0.6 }).value, 8.0);
}

#[test]
fn energy_cost_and_refinery_margin() {
    use formulas::sector_finance::formulas::{CrackSpreadInput, LcoeInput, LevelisedCostOfEnergyFormula, RefineryCrackSpreadFormula};
    // 5,000,000 / 100,000
    assert_eq!(check(LevelisedCostOfEnergyFormula, LcoeInput { pv_of_costs: 5_000_000.0, pv_of_generation_mwh: 100_000.0 }).value, 50.0);
    // same as the commodity 3-2-1 spread: 65 / 3
    assert_eq!(check(RefineryCrackSpreadFormula, CrackSpreadInput { gasoline_price_per_barrel: 90.0, distillate_price_per_barrel: 95.0, crude_price_per_barrel: 70.0 }).value, 21.67);
}

#[test]
fn monthly_prepayment_and_pool_coupon() {
    use formulas::structured_finance::formulas::{PoolInput, SingleMonthlyMortalityFormula, SmmInput, WeightedAverageCouponFormula};
    // twelve months of it compound back to 6%: 1 - 0.994857^12
    assert_eq!(check(SingleMonthlyMortalityFormula, SmmInput { cpr: 0.06 }).value, 0.005143);
    // (5 + 21) / 400
    assert_eq!(check(WeightedAverageCouponFormula, PoolInput { balances: vec![100.0, 300.0], rates_or_terms: vec![0.05, 0.07] }).value, 0.065);
}

#[test]
fn order_quantity_and_cash_cycle() {
    use formulas::supply_chain::formulas::{CashToCashFormula, CashToCashInput, EoqFormula, EoqInput};
    // sqrt(2 x 1,000 x 10 / 0.5); at 200, ordering and holding both cost 50
    assert_eq!(check(EoqFormula, EoqInput { annual_demand: 1_000.0, order_cost: 10.0, holding_cost_per_unit: 0.5 }).eoq, 200.0);
    // 60 + 45 - 30
    assert_eq!(check(CashToCashFormula, CashToCashInput { dsi: 60.0, dso: 45.0, dpo: 30.0 }).cash_to_cash_days, 75.0);
}

#[test]
fn factoring_and_forfaiting() {
    use formulas::trade_finance::formulas::{FactoringProceedsFormula, FactoringProceedsInput, ForfaitingDiscountFormula, ForfaitingDiscountInput};
    // 80,000 - 2,500
    assert_eq!(check(FactoringProceedsFormula, FactoringProceedsInput { invoice_amount: 100_000.0, advance_rate_pct: 80.0, discount_fee: 2_000.0, service_fee: 500.0 }).net_proceeds, 77_500.0);
    // 6% for 180/360 of a year
    assert_eq!(check(ForfaitingDiscountFormula, ForfaitingDiscountInput { face_value: 1_000_000.0, discount_rate_pct: 6.0, days_to_maturity: 175, grace_days: 5 }).discount_amount, 30_000.0);
}

#[test]
fn loss_harvesting_and_estate_tax() {
    use formulas::wealth_management::formulas::{EstateTaxInput, EstateTaxLiabilityFormula, TaxHarvestInput, TaxLossHarvestingBenefitFormula};
    // 15% of 100,000
    assert_eq!(check(TaxLossHarvestingBenefitFormula, TaxHarvestInput { realised_losses: 100_000.0, capital_gains_tax_rate: 0.15 }).value, 15_000.0);
    // 40% of the 1,000,000 above the limit
    assert_eq!(check(EstateTaxLiabilityFormula, EstateTaxInput { gross_estate_value: 2_000_000.0, exemption_limit: 1_000_000.0, marginal_tax_rate: 0.4 }).value, 400_000.0);
}
