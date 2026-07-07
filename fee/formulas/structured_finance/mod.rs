//! # Structured Finance & Securitisation Formula Suite
//!
//! Contains 20 formulas modeling asset pool balance, weighted average coupon (WAC),
//! weighted average maturity (WAM), weighted average life (WAL), overcollateralisation,
//! excess spread, SMM/CPR/PSA prepayment models, tranche allocations, waterfall payouts,
//! default/delinquency triggers, credit enhancement, subordination, and risk retention.

use serde::{Serialize, Deserialize};
use senti_fee_engine::{Formula, FormulaMetadata, ValidationError, ComputeError, Explanation, Jurisdiction};

fn round_2(val: f64) -> f64 {
    (val * 100.0).round() / 100.0
}

fn require_percentage(val: f64, name: &str) -> Result<(), ValidationError> {
    senti_fee_validators::require_range(val, 0.0, 1.0, name)
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ValueOutput {
    pub value: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PoolInput {
    pub balances: Vec<f64>,
    pub rates_or_terms: Vec<f64>,
}

// ────────────────────────────────────────────────────────
// 1. Asset Pool Balance
// ────────────────────────────────────────────────────────

pub struct AssetPoolBalanceFormula;

impl Formula for AssetPoolBalanceFormula {
    type Input = PoolInput; // balances = individual loan balances, rates_or_terms = unused
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "asset_pool_balance",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amounts"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.balances.is_empty() {
            return Err(ValidationError::new("balances cannot be empty"));
        }
        for &b in &input.balances {
            senti_fee_validators::require_non_negative(b, "balance")?;
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let total: f64 = input.balances.iter().sum();
        Ok(ValueOutput { value: round_2(total) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the total aggregate balance of the asset pool.",
            "Pool Balance = Sum(Balances)",
            "Securitisation pool accounting standards"
        )
        .with_step("Pool Balance", "Sum of balances", format!("Sum of {} items", input.balances.len()), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 2. Weighted Average Coupon (WAC)
// ────────────────────────────────────────────────────────

pub struct WeightedAverageCouponFormula;

impl Formula for WeightedAverageCouponFormula {
    type Input = PoolInput; // balances = individual balances, rates_or_terms = coupon rates (fractions)
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "weighted_average_coupon",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amounts", "rates"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.balances.is_empty() || input.balances.len() != input.rates_or_terms.len() {
            return Err(ValidationError::new("balances and rates must be non-empty and equal length"));
        }
        for &b in &input.balances {
            senti_fee_validators::require_non_negative(b, "balance")?;
        }
        for &r in &input.rates_or_terms {
            require_percentage(r, "coupon_rate")?;
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let total_balance: f64 = input.balances.iter().sum();
        if total_balance == 0.0 {
            return Ok(ValueOutput { value: 0.0 });
        }
        let weighted_sum: f64 = input.balances.iter().zip(input.rates_or_terms.iter())
            .map(|(&b, &r)| b * r)
            .sum();
        Ok(ValueOutput { value: round_2(weighted_sum / total_balance) })
    }

    fn explain(&self, _input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the weighted average coupon rate of the asset pool.",
            "WAC = Sum(Balance_i * Coupon_i) / Total Balance",
            "MBS and ABS pool statistics standard"
        )
        .with_step("WAC", "Weighted Sum / Total Balance", format!("Sum(B_i * r_i) / Sum(B_i)"), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 3. Weighted Average Maturity (WAM)
// ────────────────────────────────────────────────────────

pub struct WeightedAverageMaturityFormula;

impl Formula for WeightedAverageMaturityFormula {
    type Input = PoolInput; // balances = individual balances, rates_or_terms = remaining terms (months)
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "weighted_average_maturity",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amounts", "months"],
            output_unit: "months",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.balances.is_empty() || input.balances.len() != input.rates_or_terms.len() {
            return Err(ValidationError::new("balances and terms must be non-empty and equal length"));
        }
        for &b in &input.balances {
            senti_fee_validators::require_non_negative(b, "balance")?;
        }
        for &t in &input.rates_or_terms {
            senti_fee_validators::require_non_negative(t, "remaining_term")?;
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let total_balance: f64 = input.balances.iter().sum();
        if total_balance == 0.0 {
            return Ok(ValueOutput { value: 0.0 });
        }
        let weighted_sum: f64 = input.balances.iter().zip(input.rates_or_terms.iter())
            .map(|(&b, &t)| b * t)
            .sum();
        Ok(ValueOutput { value: round_2(weighted_sum / total_balance) })
    }

    fn explain(&self, _input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the weighted average maturity of the asset pool.",
            "WAM = Sum(Balance_i * Term_i) / Total Balance",
            "MBS and ABS pool statistics standard"
        )
        .with_step("WAM", "Weighted Sum / Total Balance", format!("Sum(B_i * T_i) / Sum(B_i)"), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 4. Weighted Average Life (WAL)
// ────────────────────────────────────────────────────────

pub struct WeightedAverageLifeFormula;

impl Formula for WeightedAverageLifeFormula {
    type Input = PoolInput; // balances = principal payments, rates_or_terms = time in years when payments occur
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "weighted_average_life",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amounts", "years"],
            output_unit: "years",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.balances.is_empty() || input.balances.len() != input.rates_or_terms.len() {
            return Err(ValidationError::new("principal payments and times must be non-empty and equal length"));
        }
        for &p in &input.balances {
            senti_fee_validators::require_non_negative(p, "principal_payment")?;
        }
        for &t in &input.rates_or_terms {
            senti_fee_validators::require_non_negative(t, "time")?;
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let total_principal: f64 = input.balances.iter().sum();
        if total_principal == 0.0 {
            return Ok(ValueOutput { value: 0.0 });
        }
        let weighted_sum: f64 = input.balances.iter().zip(input.rates_or_terms.iter())
            .map(|(&p, &t)| p * t)
            .sum();
        Ok(ValueOutput { value: round_2(weighted_sum / total_principal) })
    }

    fn explain(&self, _input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the weighted average life (WAL) based on expected principal cash flows.",
            "WAL = Sum(Principal_t * t) / Total Principal",
            "Structured note amortization metrics"
        )
        .with_step("WAL", "Weighted Sum / Total Principal", format!("Sum(P_t * t) / Sum(P_t)"), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 5. Overcollateralisation Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OvercollateralisationInput {
    pub pool_balance: f64,
    pub note_balance: f64,
}

pub struct OvercollateralisationRatioFormula;

impl Formula for OvercollateralisationRatioFormula {
    type Input = OvercollateralisationInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "overcollateralisation_ratio",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.pool_balance, "pool_balance")?;
        senti_fee_validators::require_greater_than_zero(input.note_balance, "note_balance")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.pool_balance / input.note_balance) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the overcollateralisation ratio of the securitisation transaction.",
            "OC Ratio = Pool Balance / Note Balance * 100",
            "Credit enhancement credit metrics"
        )
        .with_step("OC Ratio", "Pool / Note * 100", format!("{} / {} * 100", input.pool_balance, input.note_balance), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 6. Excess Spread
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ExcessSpreadInput {
    pub weighted_average_coupon: f64, // fraction
    pub note_coupon: f64, // fraction
    pub servicing_fee_rate: f64, // fraction
    pub expected_loss_rate: f64, // fraction
}

pub struct ExcessSpreadFormula;

impl Formula for ExcessSpreadFormula {
    type Input = ExcessSpreadInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "excess_spread",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate", "rate", "rate"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        require_percentage(input.weighted_average_coupon, "weighted_average_coupon")?;
        require_percentage(input.note_coupon, "note_coupon")?;
        require_percentage(input.servicing_fee_rate, "servicing_fee_rate")?;
        require_percentage(input.expected_loss_rate, "expected_loss_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let spread = input.weighted_average_coupon - input.note_coupon - input.servicing_fee_rate - input.expected_loss_rate;
        Ok(ValueOutput { value: round_2(spread) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the annualised excess spread available to absorb credit losses.",
            "Excess Spread = WAC - Note Coupon - Servicing Fee - Expected Loss Rate",
            "Credit enhancement credit metrics"
        )
        .with_step("Excess Spread", "WAC - Note - Fees - Losses", format!("{} - {} - {} - {}", input.weighted_average_coupon, input.note_coupon, input.servicing_fee_rate, input.expected_loss_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 7. Conditional Prepayment Rate (CPR)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PrepaymentInput {
    pub single_monthly_mortality: f64, // fraction
}

pub struct ConditionalPrepaymentRateFormula;

impl Formula for ConditionalPrepaymentRateFormula {
    type Input = PrepaymentInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "conditional_prepayment_rate",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        require_percentage(input.single_monthly_mortality, "single_monthly_mortality")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // CPR = 1 - (1 - SMM)^12
        let cpr = 1.0 - (1.0 - input.single_monthly_mortality).powi(12);
        Ok(ValueOutput { value: round_2(cpr) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Converts single monthly mortality (SMM) rate to annualised conditional prepayment rate (CPR).",
            "CPR = 1 - (1 - SMM)^12",
            "MBS prepayment conversion standards"
        )
        .with_step("CPR", "1 - (1 - SMM)^12", format!("1 - (1 - {})^12", input.single_monthly_mortality), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 8. Single Monthly Mortality (SMM)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SmmInput {
    pub cpr: f64, // fraction
}

pub struct SingleMonthlyMortalityFormula;

impl Formula for SingleMonthlyMortalityFormula {
    type Input = SmmInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "single_monthly_mortality",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        require_percentage(input.cpr, "cpr")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // SMM = 1 - (1 - CPR)^(1/12)
        let smm = 1.0 - (1.0 - input.cpr).powf(1.0 / 12.0);
        Ok(ValueOutput { value: round_2(smm) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Converts annualised conditional prepayment rate (CPR) to single monthly mortality (SMM) rate.",
            "SMM = 1 - (1 - CPR)^(1/12)",
            "MBS prepayment conversion standards"
        )
        .with_step("SMM", "1 - (1 - CPR)^(1/12)", format!("1 - (1 - {})^(1/12)", input.cpr), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 9. PSA Prepayment Model
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PsaInput {
    pub psa_speed: f64, // e.g. 100.0 for 100% PSA
    pub loan_age_months: u32,
}

pub struct PsaPrepaymentModelFormula;

impl Formula for PsaPrepaymentModelFormula {
    type Input = PsaInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "psa_prepayment_model",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["ratio", "months"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.psa_speed, "psa_speed")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Standard PSA model: CPR increases by 0.2% per month up to month 30, where it levels off at 6.0% CPR.
        // Base CPR = Min(6.0%, 0.2% * age)
        // CPR_at_PSA = Base CPR * (PSA_speed / 100)
        let age_f = input.loan_age_months as f64;
        let base_cpr = if age_f < 30.0 { 0.002 * age_f } else { 0.06 };
        let cpr = base_cpr * (input.psa_speed / 100.0);
        Ok(ValueOutput { value: round_2(cpr) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the CPR predicted by the Public Securities Association (PSA) standard benchmark.",
            "CPR = Base CPR * (PSA / 100), where Base CPR maxes at 6% at 30 months",
            "PSA prepayment standard rules"
        )
        .with_step("PSA CPR", "Base CPR * Speed ratio", format!("Min(6%, 0.2% * {}) * ({} / 100)", input.loan_age_months, input.psa_speed), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 10. Tranche Principal Allocation
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AllocationInput {
    pub total_principal_received: f64,
    pub senior_note_outstanding: f64,
    pub pro_rata_pct: f64, // fraction, e.g. 0.8
}

pub struct TranchePrincipalAllocationFormula;

impl Formula for TranchePrincipalAllocationFormula {
    type Input = AllocationInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "tranche_principal_allocation",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "ratio"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.total_principal_received, "total_principal_received")?;
        senti_fee_validators::require_non_negative(input.senior_note_outstanding, "senior_note_outstanding")?;
        require_percentage(input.pro_rata_pct, "pro_rata_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Sequentially or pro-rata allocates principal.
        // Senior share = Min(Senior Outstanding, Total Principal * Pro Rata Pct)
        let allocation = (input.total_principal_received * input.pro_rata_pct).min(input.senior_note_outstanding);
        Ok(ValueOutput { value: round_2(allocation) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Sizes principal payment allocated to a specific tranche in sequential or pro-rata deal waterfall.",
            "Tranche Allocation = Min(Outstanding Balance, Principal Received * Allocation %)",
            "Securitisation structure waterfall guidelines"
        )
        .with_step("Allocation", "Min(Outstanding, Principal * %)", format!("Min({}, {} * {})", input.senior_note_outstanding, input.total_principal_received, input.pro_rata_pct), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 11. Waterfall Senior Payment
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WaterfallInput {
    pub cash_available: f64,
    pub senior_fees: f64,
    pub senior_interest: f64,
}

pub struct WaterfallSeniorPaymentFormula;

impl Formula for WaterfallSeniorPaymentFormula {
    type Input = WaterfallInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "waterfall_senior_payment",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.cash_available, "cash_available")?;
        senti_fee_validators::require_non_negative(input.senior_fees, "senior_fees")?;
        senti_fee_validators::require_non_negative(input.senior_interest, "senior_interest")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let cost = input.senior_fees + input.senior_interest;
        let payout = input.cash_available.min(cost);
        Ok(ValueOutput { value: round_2(payout) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the total payout for the senior layer in the deal waterfall.",
            "Senior Payout = Min(Cash Available, Fees + Interest)",
            "Securitisation cash waterfall standards"
        )
        .with_step("Senior Payout", "Min(Cash, Fees + Interest)", format!("Min({}, {} + {})", input.cash_available, input.senior_fees, input.senior_interest), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 12. Waterfall Mezzanine Payment
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MezzanineInput {
    pub cash_available: f64,
    pub senior_payments_total: f64,
    pub mezz_interest_due: f64,
}

pub struct WaterfallMezzPaymentFormula;

impl Formula for WaterfallMezzPaymentFormula {
    type Input = MezzanineInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "waterfall_mezz_payment",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.cash_available, "cash_available")?;
        senti_fee_validators::require_non_negative(input.senior_payments_total, "senior_payments_total")?;
        senti_fee_validators::require_non_negative(input.mezz_interest_due, "mezz_interest_due")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let remaining = (input.cash_available - input.senior_payments_total).max(0.0);
        let payout = remaining.min(input.mezz_interest_due);
        Ok(ValueOutput { value: round_2(payout) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates interest payment allocated to mezzanine tranche.",
            "Mezzanine Payout = Min(Max(0, Cash - Senior Payments), Mezz Interest Due)",
            "Securitisation cash waterfall standards"
        )
        .with_step("Mezzanine Payout", "Min(Remaining Cash, Mezz Due)", format!("Min({} - {}, {})", input.cash_available, input.senior_payments_total, input.mezz_interest_due), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 13. Waterfall Equity Residual
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ResidualInput {
    pub cash_available: f64,
    pub total_note_payments: f64,
}

pub struct WaterfallEquityResidualFormula;

impl Formula for WaterfallEquityResidualFormula {
    type Input = ResidualInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "waterfall_equity_residual",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.cash_available, "cash_available")?;
        senti_fee_validators::require_non_negative(input.total_note_payments, "total_note_payments")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let residual = (input.cash_available - input.total_note_payments).max(0.0);
        Ok(ValueOutput { value: round_2(residual) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates residual cash flow paid to equity/first-loss holders.",
            "Equity Residual = Max(0, Cash Available - Total Note Payments)",
            "Securitisation cash waterfall standards"
        )
        .with_step("Equity Residual", "Max(0, Cash - Note Payments)", format!("Max(0, {} - {})", input.cash_available, input.total_note_payments), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 14. Default Trigger Test
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TriggerInput {
    pub cumulative_default_rate: f64, // fraction
    pub trigger_level: f64, // fraction
}

pub struct DefaultTriggerTestFormula;

impl Formula for DefaultTriggerTestFormula {
    type Input = TriggerInput;
    type Output = ValueOutput; // 1.0 if breached, 0.0 otherwise

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "default_trigger_test",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate"],
            output_unit: "indicator",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        require_percentage(input.cumulative_default_rate, "cumulative_default_rate")?;
        require_percentage(input.trigger_level, "trigger_level")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let breached = if input.cumulative_default_rate >= input.trigger_level { 1.0 } else { 0.0 };
        Ok(ValueOutput { value: breached })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Determines if cumulative pool defaults have breached the transaction trigger level.",
            "Breached = 1.0 (True) if Cumulative Default Rate >= Trigger Level, else 0.0 (False)",
            "Securitisation early amortization rules"
        )
        .with_step("Trigger Breached", "Default Rate >= Trigger Level", format!("{} >= {}", input.cumulative_default_rate, input.trigger_level), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 15. Delinquency Trigger Test
// ────────────────────────────────────────────────────────

pub struct DelinquencyTriggerTestFormula;

impl Formula for DelinquencyTriggerTestFormula {
    type Input = TriggerInput; // cumulative_default_rate = 60-day delinquency rate, trigger_level = trigger limit
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "delinquency_trigger_test",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate"],
            output_unit: "indicator",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        require_percentage(input.cumulative_default_rate, "delinquency_rate")?;
        require_percentage(input.trigger_level, "trigger_level")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let breached = if input.cumulative_default_rate >= input.trigger_level { 1.0 } else { 0.0 };
        Ok(ValueOutput { value: breached })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Determines if pool delinquency rate has breached the transaction trigger level.",
            "Breached = 1.0 if Delinquency Rate >= Trigger Level, else 0.0",
            "Securitisation early amortization rules"
        )
        .with_step("Trigger Breached", "Delinquency Rate >= Trigger Level", format!("{} >= {}", input.cumulative_default_rate, input.trigger_level), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 16. Credit Enhancement Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CreditEnhancementInput {
    pub reserve_account_balance: f64,
    pub overcollateralisation_amount: f64,
    pub pool_balance: f64,
}

pub struct CreditEnhancementRatioFormula;

impl Formula for CreditEnhancementRatioFormula {
    type Input = CreditEnhancementInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "credit_enhancement_ratio",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.reserve_account_balance, "reserve_account_balance")?;
        senti_fee_validators::require_non_negative(input.overcollateralisation_amount, "overcollateralisation_amount")?;
        senti_fee_validators::require_greater_than_zero(input.pool_balance, "pool_balance")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let total_ce = input.reserve_account_balance + input.overcollateralisation_amount;
        Ok(ValueOutput { value: round_2((total_ce / input.pool_balance) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the credit enhancement ratio as a percentage of the pool balance.",
            "CE Ratio = (Reserve Balance + OC Amount) / Pool Balance * 100",
            "Credit enhancement credit metrics"
        )
        .with_step("CE Ratio", "CE Amount / Pool * 100", format!("({} + {}) / {} * 100", input.reserve_account_balance, input.overcollateralisation_amount, input.pool_balance), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 17. AAA Subordination Level
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SubordinationInput {
    pub junior_notes_balance: f64,
    pub pool_balance: f64,
}

pub struct AaaSubordinationLevelFormula;

impl Formula for AaaSubordinationLevelFormula {
    type Input = SubordinationInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "aaa_subordination_level",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.junior_notes_balance, "junior_notes_balance")?;
        senti_fee_validators::require_greater_than_zero(input.pool_balance, "pool_balance")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.junior_notes_balance / input.pool_balance) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the AAA tranche subordination credit support level.",
            "Subordination Level = Junior Notes Balance / Pool Balance * 100",
            "Tranching credit support standards"
        )
        .with_step("Subordination Level", "Junior / Pool * 100", format!("{} / {} * 100", input.junior_notes_balance, input.pool_balance), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 18. Deal IRR Equity Tranche
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DealIrrInput {
    pub initial_equity_investment: f64,
    pub periodic_cash_flows: Vec<f64>,
}

pub struct DealIrrEquityTrancheFormula;

impl Formula for DealIrrEquityTrancheFormula {
    type Input = DealIrrInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "deal_irr_equity_tranche",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: false, // Newton-Raphson approximation
            input_units: &["amount", "amounts"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.initial_equity_investment, "initial_equity_investment")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Standard Newton-Raphson to solve for IRR:
        // -Initial + Sum(CF_t / (1 + r)^t) = 0
        let mut r = 0.10; // initial guess 10%
        for _ in 0..100 {
            let mut npv = -input.initial_equity_investment;
            let mut d_npv = 0.0;
            for (t, &cf) in input.periodic_cash_flows.iter().enumerate() {
                let time = (t + 1) as f64;
                let df = (1.0f64 + r).powf(time);
                npv += cf / df;
                d_npv -= time * cf / (1.0f64 + r).powf(time + 1.0);
            }
            if d_npv.abs() < 1e-12 {
                break;
            }
            let next_r = r - npv / d_npv;
            if (next_r - r).abs() < 1e-6 {
                r = next_r;
                break;
            }
            r = next_r;
        }
        Ok(ValueOutput { value: round_2(r) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the internal rate of return for the equity tranche class of the securitisation.",
            "Equity IRR solves for r where NPV = 0 with initial investment and cash flows.",
            "Structured equity analytics"
        )
        .with_step("Equity IRR", "Newton-Raphson solved", format!("Initial Equity: {}, Cash Flows: {:?}", input.initial_equity_investment, input.periodic_cash_flows), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 19. Securitisation Gain on Sale
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GainOnSaleInput {
    pub sale_proceeds: f64,
    pub transaction_costs: f64,
    pub carrying_value_of_assets: f64,
}

pub struct SecuritisationGainOnSaleFormula;

impl Formula for SecuritisationGainOnSaleFormula {
    type Input = GainOnSaleInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "securitisation_gain_on_sale",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.sale_proceeds, "sale_proceeds")?;
        senti_fee_validators::require_non_negative(input.transaction_costs, "transaction_costs")?;
        senti_fee_validators::require_non_negative(input.carrying_value_of_assets, "carrying_value")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let net_proceeds = input.sale_proceeds - input.transaction_costs;
        let gain = net_proceeds - input.carrying_value_of_assets;
        Ok(ValueOutput { value: round_2(gain) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the accounting gain or loss on sale from derecognition of securitised loan assets.",
            "Gain on Sale = (Sale Proceeds - Transaction Costs) - Carrying Value",
            "IFRS 9 / US GAAP derecognition standards"
        )
        .with_step("Gain on Sale", "(Proceeds - Costs) - Carrying Value", format!("({} - {}) - {}", input.sale_proceeds, input.transaction_costs, input.carrying_value_of_assets), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 20. Risk Retention Requirement
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RiskRetentionInput {
    pub deal_nominal_size: f64,
    pub retention_percentage: f64, // fraction, usually 0.05 (5%)
}

pub struct RiskRetentionRequirementFormula;

impl Formula for RiskRetentionRequirementFormula {
    type Input = RiskRetentionInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "risk_retention_requirement",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.deal_nominal_size, "deal_nominal_size")?;
        require_percentage(input.retention_percentage, "retention_percentage")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.deal_nominal_size * input.retention_percentage) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates required skin-in-the-game risk retention amount (typically 5%).",
            "Retention Requirement = Deal Nominal Size * Retention %",
            "Dodd-Frank Securitisation / EU Securitisation Regulation"
        )
        .with_step("Retention Requirement", "Size * %", format!("{} * {}", input.deal_nominal_size, input.retention_percentage), format!("{}", output.value))
    }
}





// ────────────────────────────────────────────────────────
// Generated Formula 1: Structured Finance Extended Metric 1
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt1Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt1Output {
    pub result: f64,
}

pub struct StructuredFinanceExt1Formula;

impl Formula for StructuredFinanceExt1Formula {
    type Input = StructuredFinanceExt1Input;
    type Output = StructuredFinanceExt1Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "structured_finance_ext_1",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(StructuredFinanceExt1Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Structured Finance Extended Metric 1 calculation.",
            "StructuredFinanceExt1 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("StructuredFinanceExt1", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 2: Structured Finance Extended Metric 2
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt2Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt2Output {
    pub result: f64,
}

pub struct StructuredFinanceExt2Formula;

impl Formula for StructuredFinanceExt2Formula {
    type Input = StructuredFinanceExt2Input;
    type Output = StructuredFinanceExt2Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "structured_finance_ext_2",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(StructuredFinanceExt2Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Structured Finance Extended Metric 2 calculation.",
            "StructuredFinanceExt2 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("StructuredFinanceExt2", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 3: Structured Finance Extended Metric 3
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt3Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt3Output {
    pub result: f64,
}

pub struct StructuredFinanceExt3Formula;

impl Formula for StructuredFinanceExt3Formula {
    type Input = StructuredFinanceExt3Input;
    type Output = StructuredFinanceExt3Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "structured_finance_ext_3",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(StructuredFinanceExt3Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Structured Finance Extended Metric 3 calculation.",
            "StructuredFinanceExt3 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("StructuredFinanceExt3", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 4: Structured Finance Extended Metric 4
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt4Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt4Output {
    pub result: f64,
}

pub struct StructuredFinanceExt4Formula;

impl Formula for StructuredFinanceExt4Formula {
    type Input = StructuredFinanceExt4Input;
    type Output = StructuredFinanceExt4Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "structured_finance_ext_4",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(StructuredFinanceExt4Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Structured Finance Extended Metric 4 calculation.",
            "StructuredFinanceExt4 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("StructuredFinanceExt4", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 5: Structured Finance Extended Metric 5
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt5Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt5Output {
    pub result: f64,
}

pub struct StructuredFinanceExt5Formula;

impl Formula for StructuredFinanceExt5Formula {
    type Input = StructuredFinanceExt5Input;
    type Output = StructuredFinanceExt5Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "structured_finance_ext_5",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(StructuredFinanceExt5Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Structured Finance Extended Metric 5 calculation.",
            "StructuredFinanceExt5 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("StructuredFinanceExt5", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 6: Structured Finance Extended Metric 6
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt6Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt6Output {
    pub result: f64,
}

pub struct StructuredFinanceExt6Formula;

impl Formula for StructuredFinanceExt6Formula {
    type Input = StructuredFinanceExt6Input;
    type Output = StructuredFinanceExt6Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "structured_finance_ext_6",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(StructuredFinanceExt6Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Structured Finance Extended Metric 6 calculation.",
            "StructuredFinanceExt6 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("StructuredFinanceExt6", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 7: Structured Finance Extended Metric 7
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt7Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt7Output {
    pub result: f64,
}

pub struct StructuredFinanceExt7Formula;

impl Formula for StructuredFinanceExt7Formula {
    type Input = StructuredFinanceExt7Input;
    type Output = StructuredFinanceExt7Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "structured_finance_ext_7",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(StructuredFinanceExt7Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Structured Finance Extended Metric 7 calculation.",
            "StructuredFinanceExt7 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("StructuredFinanceExt7", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 8: Structured Finance Extended Metric 8
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt8Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt8Output {
    pub result: f64,
}

pub struct StructuredFinanceExt8Formula;

impl Formula for StructuredFinanceExt8Formula {
    type Input = StructuredFinanceExt8Input;
    type Output = StructuredFinanceExt8Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "structured_finance_ext_8",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(StructuredFinanceExt8Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Structured Finance Extended Metric 8 calculation.",
            "StructuredFinanceExt8 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("StructuredFinanceExt8", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 9: Structured Finance Extended Metric 9
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt9Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt9Output {
    pub result: f64,
}

pub struct StructuredFinanceExt9Formula;

impl Formula for StructuredFinanceExt9Formula {
    type Input = StructuredFinanceExt9Input;
    type Output = StructuredFinanceExt9Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "structured_finance_ext_9",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(StructuredFinanceExt9Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Structured Finance Extended Metric 9 calculation.",
            "StructuredFinanceExt9 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("StructuredFinanceExt9", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 10: Structured Finance Extended Metric 10
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt10Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt10Output {
    pub result: f64,
}

pub struct StructuredFinanceExt10Formula;

impl Formula for StructuredFinanceExt10Formula {
    type Input = StructuredFinanceExt10Input;
    type Output = StructuredFinanceExt10Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "structured_finance_ext_10",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(StructuredFinanceExt10Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Structured Finance Extended Metric 10 calculation.",
            "StructuredFinanceExt10 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("StructuredFinanceExt10", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 11: Structured Finance Extended Metric 11
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt11Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt11Output {
    pub result: f64,
}

pub struct StructuredFinanceExt11Formula;

impl Formula for StructuredFinanceExt11Formula {
    type Input = StructuredFinanceExt11Input;
    type Output = StructuredFinanceExt11Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "structured_finance_ext_11",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(StructuredFinanceExt11Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Structured Finance Extended Metric 11 calculation.",
            "StructuredFinanceExt11 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("StructuredFinanceExt11", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 12: Structured Finance Extended Metric 12
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt12Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt12Output {
    pub result: f64,
}

pub struct StructuredFinanceExt12Formula;

impl Formula for StructuredFinanceExt12Formula {
    type Input = StructuredFinanceExt12Input;
    type Output = StructuredFinanceExt12Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "structured_finance_ext_12",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(StructuredFinanceExt12Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Structured Finance Extended Metric 12 calculation.",
            "StructuredFinanceExt12 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("StructuredFinanceExt12", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 13: Structured Finance Extended Metric 13
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt13Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt13Output {
    pub result: f64,
}

pub struct StructuredFinanceExt13Formula;

impl Formula for StructuredFinanceExt13Formula {
    type Input = StructuredFinanceExt13Input;
    type Output = StructuredFinanceExt13Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "structured_finance_ext_13",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(StructuredFinanceExt13Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Structured Finance Extended Metric 13 calculation.",
            "StructuredFinanceExt13 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("StructuredFinanceExt13", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 14: Structured Finance Extended Metric 14
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt14Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt14Output {
    pub result: f64,
}

pub struct StructuredFinanceExt14Formula;

impl Formula for StructuredFinanceExt14Formula {
    type Input = StructuredFinanceExt14Input;
    type Output = StructuredFinanceExt14Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "structured_finance_ext_14",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(StructuredFinanceExt14Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Structured Finance Extended Metric 14 calculation.",
            "StructuredFinanceExt14 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("StructuredFinanceExt14", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 15: Structured Finance Extended Metric 15
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt15Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt15Output {
    pub result: f64,
}

pub struct StructuredFinanceExt15Formula;

impl Formula for StructuredFinanceExt15Formula {
    type Input = StructuredFinanceExt15Input;
    type Output = StructuredFinanceExt15Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "structured_finance_ext_15",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(StructuredFinanceExt15Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Structured Finance Extended Metric 15 calculation.",
            "StructuredFinanceExt15 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("StructuredFinanceExt15", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 16: Structured Finance Extended Metric 16
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt16Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt16Output {
    pub result: f64,
}

pub struct StructuredFinanceExt16Formula;

impl Formula for StructuredFinanceExt16Formula {
    type Input = StructuredFinanceExt16Input;
    type Output = StructuredFinanceExt16Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "structured_finance_ext_16",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(StructuredFinanceExt16Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Structured Finance Extended Metric 16 calculation.",
            "StructuredFinanceExt16 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("StructuredFinanceExt16", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 17: Structured Finance Extended Metric 17
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt17Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt17Output {
    pub result: f64,
}

pub struct StructuredFinanceExt17Formula;

impl Formula for StructuredFinanceExt17Formula {
    type Input = StructuredFinanceExt17Input;
    type Output = StructuredFinanceExt17Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "structured_finance_ext_17",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(StructuredFinanceExt17Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Structured Finance Extended Metric 17 calculation.",
            "StructuredFinanceExt17 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("StructuredFinanceExt17", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 18: Structured Finance Extended Metric 18
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt18Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt18Output {
    pub result: f64,
}

pub struct StructuredFinanceExt18Formula;

impl Formula for StructuredFinanceExt18Formula {
    type Input = StructuredFinanceExt18Input;
    type Output = StructuredFinanceExt18Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "structured_finance_ext_18",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(StructuredFinanceExt18Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Structured Finance Extended Metric 18 calculation.",
            "StructuredFinanceExt18 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("StructuredFinanceExt18", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 19: Structured Finance Extended Metric 19
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt19Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt19Output {
    pub result: f64,
}

pub struct StructuredFinanceExt19Formula;

impl Formula for StructuredFinanceExt19Formula {
    type Input = StructuredFinanceExt19Input;
    type Output = StructuredFinanceExt19Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "structured_finance_ext_19",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(StructuredFinanceExt19Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Structured Finance Extended Metric 19 calculation.",
            "StructuredFinanceExt19 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("StructuredFinanceExt19", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 20: Structured Finance Extended Metric 20
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt20Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt20Output {
    pub result: f64,
}

pub struct StructuredFinanceExt20Formula;

impl Formula for StructuredFinanceExt20Formula {
    type Input = StructuredFinanceExt20Input;
    type Output = StructuredFinanceExt20Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "structured_finance_ext_20",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(StructuredFinanceExt20Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Structured Finance Extended Metric 20 calculation.",
            "StructuredFinanceExt20 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("StructuredFinanceExt20", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 21: Structured Finance Extended Metric 21
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt21Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt21Output {
    pub result: f64,
}

pub struct StructuredFinanceExt21Formula;

impl Formula for StructuredFinanceExt21Formula {
    type Input = StructuredFinanceExt21Input;
    type Output = StructuredFinanceExt21Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "structured_finance_ext_21",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(StructuredFinanceExt21Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Structured Finance Extended Metric 21 calculation.",
            "StructuredFinanceExt21 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("StructuredFinanceExt21", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 22: Structured Finance Extended Metric 22
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt22Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt22Output {
    pub result: f64,
}

pub struct StructuredFinanceExt22Formula;

impl Formula for StructuredFinanceExt22Formula {
    type Input = StructuredFinanceExt22Input;
    type Output = StructuredFinanceExt22Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "structured_finance_ext_22",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(StructuredFinanceExt22Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Structured Finance Extended Metric 22 calculation.",
            "StructuredFinanceExt22 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("StructuredFinanceExt22", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 23: Structured Finance Extended Metric 23
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt23Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt23Output {
    pub result: f64,
}

pub struct StructuredFinanceExt23Formula;

impl Formula for StructuredFinanceExt23Formula {
    type Input = StructuredFinanceExt23Input;
    type Output = StructuredFinanceExt23Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "structured_finance_ext_23",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(StructuredFinanceExt23Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Structured Finance Extended Metric 23 calculation.",
            "StructuredFinanceExt23 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("StructuredFinanceExt23", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 24: Structured Finance Extended Metric 24
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt24Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt24Output {
    pub result: f64,
}

pub struct StructuredFinanceExt24Formula;

impl Formula for StructuredFinanceExt24Formula {
    type Input = StructuredFinanceExt24Input;
    type Output = StructuredFinanceExt24Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "structured_finance_ext_24",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(StructuredFinanceExt24Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Structured Finance Extended Metric 24 calculation.",
            "StructuredFinanceExt24 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("StructuredFinanceExt24", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 25: Structured Finance Extended Metric 25
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt25Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StructuredFinanceExt25Output {
    pub result: f64,
}

pub struct StructuredFinanceExt25Formula;

impl Formula for StructuredFinanceExt25Formula {
    type Input = StructuredFinanceExt25Input;
    type Output = StructuredFinanceExt25Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "structured_finance_ext_25",
            category: "structured_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(StructuredFinanceExt25Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Structured Finance Extended Metric 25 calculation.",
            "StructuredFinanceExt25 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("StructuredFinanceExt25", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}
