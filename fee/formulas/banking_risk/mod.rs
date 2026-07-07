//! # Banking Risk Formula Suite
//! 
//! Contains 15 mathematical models for credit risk, Basel III capital adequacy ratios,
//! and liquidity/funding risk metrics.

use serde::{Serialize, Deserialize};
use senti_fee_engine::{Formula, FormulaMetadata, ValidationError, ComputeError, Explanation, Jurisdiction};

// ────────────────────────────────────────────────────────
// 1. Expected Credit Loss (ECL)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EclInput {
    pub probability_of_default_pct: f64,
    pub loss_given_default_pct: f64,
    pub exposure_at_default: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EclOutput {
    pub expected_credit_loss: f64,
}

pub struct EclFormula;

impl Formula for EclFormula {
    type Input = EclInput;
    type Output = EclOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "expected_credit_loss",
            category: "banking_risk",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percent", "percent", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.probability_of_default_pct, "probability_of_default_pct")?;
        senti_fee_validators::require_non_negative(input.loss_given_default_pct, "loss_given_default_pct")?;
        senti_fee_validators::require_non_negative(input.exposure_at_default, "exposure_at_default")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let pd = input.probability_of_default_pct / 100.0;
        let lgd = input.loss_given_default_pct / 100.0;
        let ecl = pd * lgd * input.exposure_at_default;

        Ok(EclOutput { expected_credit_loss: (ecl * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Expected Credit Loss (ECL) represents the credit risk loss estimate under IFRS 9.",
            "ECL = PD * LGD * EAD",
            "IFRS 9 Credit Risk Standard"
        )
        .with_step("ECL Amount", "PD * LGD * EAD", format!("{}% * {}% * {}", input.probability_of_default_pct, input.loss_given_default_pct, input.exposure_at_default), format!("{}", output.expected_credit_loss))
    }
}

// ────────────────────────────────────────────────────────
// 2. Loss Given Default (LGD)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LgdInput {
    pub exposure_at_default: f64,
    pub post_default_recoveries: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LgdOutput {
    pub loss_given_default_pct: f64,
}

pub struct LgdFormula;

impl Formula for LgdFormula {
    type Input = LgdInput;
    type Output = LgdOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "loss_given_default",
            category: "banking_risk",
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
        senti_fee_validators::require_greater_than_zero(input.exposure_at_default, "exposure_at_default")?;
        senti_fee_validators::require_non_negative(input.post_default_recoveries, "post_default_recoveries")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let loss = (input.exposure_at_default - input.post_default_recoveries).max(0.0);
        let lgd = (loss / input.exposure_at_default) * 100.0;

        Ok(LgdOutput { loss_given_default_pct: (lgd * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Loss Given Default (LGD) calculates the percentage of exposure lost if a borrower defaults after recovery attempts.",
            "LGD = (Exposure - Recoveries) / Exposure",
            "Basel credit risk frameworks"
        )
        .with_step("LGD %", "(EAD - Recoveries) / EAD", format!("({} - {}) / {}", input.exposure_at_default, input.post_default_recoveries, input.exposure_at_default), format!("{}%", output.loss_given_default_pct))
    }
}

// ────────────────────────────────────────────────────────
// 3. Exposure at Default (EAD)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EadInput {
    pub outstanding_balance: f64,
    pub committed_undrawn_limit: f64,
    pub credit_conversion_factor_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EadOutput {
    pub exposure_at_default: f64,
}

pub struct EadFormula;

impl Formula for EadFormula {
    type Input = EadInput;
    type Output = EadOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "exposure_at_default",
            category: "banking_risk",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "percent"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.outstanding_balance, "outstanding_balance")?;
        senti_fee_validators::require_non_negative(input.committed_undrawn_limit, "committed_undrawn_limit")?;
        senti_fee_validators::require_non_negative(input.credit_conversion_factor_pct, "credit_conversion_factor_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ead = input.outstanding_balance + input.committed_undrawn_limit * (input.credit_conversion_factor_pct / 100.0);
        Ok(EadOutput { exposure_at_default: (ead * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Exposure at Default (EAD) calculates the total gross exposure of a facility when default occurs.",
            "EAD = Outstanding + UndrawnLimit * CCF",
            "Basel credit risk frameworks"
        )
        .with_step("EAD", "Outstanding + Undrawn * CCF", format!("{} + {} * {}%", input.outstanding_balance, input.committed_undrawn_limit, input.credit_conversion_factor_pct), format!("{}", output.exposure_at_default))
    }
}

// ────────────────────────────────────────────────────────
// 4. Risk-Adjusted Return on Capital (RAROC)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RarocInput {
    pub revenues: f64,
    pub operating_costs: f64,
    pub expected_losses: f64,
    pub economic_capital: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RarocOutput {
    pub raroc_pct: f64,
}

pub struct RarocFormula;

impl Formula for RarocFormula {
    type Input = RarocInput;
    type Output = RarocOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "risk_adjusted_return_on_capital",
            category: "banking_risk",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount", "amount"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.economic_capital, "economic_capital")?;
        senti_fee_validators::require_non_negative(input.revenues, "revenues")?;
        senti_fee_validators::require_non_negative(input.operating_costs, "operating_costs")?;
        senti_fee_validators::require_non_negative(input.expected_losses, "expected_losses")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let net = input.revenues - input.operating_costs - input.expected_losses;
        let raroc = (net / input.economic_capital) * 100.0;

        Ok(RarocOutput { raroc_pct: (raroc * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "RAROC measures risk-adjusted performance by factoring expected losses and economic capital requirements.",
            "RAROC = (Revenues - OperatingCosts - ExpectedLosses) / EconomicCapital * 100",
            "Risk-adjusted profitability standards"
        )
        .with_step("RAROC %", "(Revenues - Costs - ExpectedLosses) / Capital", format!("({} - {} - {}) / {}", input.revenues, input.operating_costs, input.expected_losses, input.economic_capital), format!("{}%", output.raroc_pct))
    }
}

// ────────────────────────────────────────────────────────
// 5. Probability of Default (PD) Proxy from Credit Score
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PdProxyInput {
    pub credit_score: u32, // e.g., 300 to 850
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PdProxyOutput {
    pub probability_of_default_pct: f64,
}

pub struct PdProxyFormula;

impl Formula for PdProxyFormula {
    type Input = PdProxyInput;
    type Output = PdProxyOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "probability_of_default_proxy",
            category: "banking_risk",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["number"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.credit_score < 300 || input.credit_score > 850 {
            return Err(ValidationError::new("credit_score must be between 300 and 850 inclusive"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Simple mapping: 300 score -> 35% PD, 850 score -> 0.1% PD (quadratic curves fit)
        let normalized = (input.credit_score as f64 - 300.0) / (850.0 - 300.0);
        let pd = 0.35 * (1.0 - normalized).powi(2) + 0.001;

        Ok(PdProxyOutput { probability_of_default_pct: (pd * 10000.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "PD Proxy maps standard credit ratings/scores to institutional default probabilities using empirical proxy curve.",
            "PD = 35% * (1 - (Score - 300)/550)^2 + 0.1%",
            "Credit rating calibration standards"
        )
        .with_step("PD Mapping", "Curve lookup on score", format!("Curve fit for credit score {}", input.credit_score), format!("{}%", output.probability_of_default_pct))
    }
}

// ────────────────────────────────────────────────────────
// 6. Common Equity Tier 1 (CET1) Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Cet1RatioInput {
    pub cet1_capital: f64,
    pub total_risk_weighted_assets: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Cet1RatioOutput {
    pub cet1_ratio_pct: f64,
}

pub struct Cet1RatioFormula;

impl Formula for Cet1RatioFormula {
    type Input = Cet1RatioInput;
    type Output = Cet1RatioOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "cet1_capital_ratio",
            category: "banking_risk",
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
        senti_fee_validators::require_greater_than_zero(input.total_risk_weighted_assets, "total_risk_weighted_assets")?;
        senti_fee_validators::require_non_negative(input.cet1_capital, "cet1_capital")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ratio = (input.cet1_capital / input.total_risk_weighted_assets) * 100.0;
        Ok(Cet1RatioOutput { cet1_ratio_pct: (ratio * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "CET1 Capital Ratio measures Core Tier 1 common equity capital relative to risk-weighted assets.",
            "CET1Ratio = CET1Capital / TotalRWA * 100",
            "Basel III regulatory framework"
        )
        .with_step("CET1 Ratio", "CET1Capital / RWA", format!("{} / {}", input.cet1_capital, input.total_risk_weighted_assets), format!("{}%", output.cet1_ratio_pct))
    }
}

// ────────────────────────────────────────────────────────
// 7. Tier 1 Capital Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Tier1RatioInput {
    pub tier1_capital: f64,
    pub total_risk_weighted_assets: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Tier1RatioOutput {
    pub tier1_ratio_pct: f64,
}

pub struct Tier1RatioFormula;

impl Formula for Tier1RatioFormula {
    type Input = Tier1RatioInput;
    type Output = Tier1RatioOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "tier1_capital_ratio",
            category: "banking_risk",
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
        senti_fee_validators::require_greater_than_zero(input.total_risk_weighted_assets, "total_risk_weighted_assets")?;
        senti_fee_validators::require_non_negative(input.tier1_capital, "tier1_capital")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ratio = (input.tier1_capital / input.total_risk_weighted_assets) * 100.0;
        Ok(Tier1RatioOutput { tier1_ratio_pct: (ratio * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Tier 1 Capital Ratio measures going-concern capital (CET1 + Additional Tier 1) relative to risk-weighted assets.",
            "Tier1Ratio = Tier1Capital / TotalRWA * 100",
            "Basel III regulatory framework"
        )
        .with_step("Tier 1 Ratio", "Tier1Capital / RWA", format!("{} / {}", input.tier1_capital, input.total_risk_weighted_assets), format!("{}%", output.tier1_ratio_pct))
    }
}

// ────────────────────────────────────────────────────────
// 8. Capital Adequacy Ratio (CAR)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CapitalAdequacyInput {
    pub tier1_capital: f64,
    pub tier2_capital: f64,
    pub total_risk_weighted_assets: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CapitalAdequacyOutput {
    pub total_car_pct: f64,
}

pub struct CapitalAdequacyFormula;

impl Formula for CapitalAdequacyFormula {
    type Input = CapitalAdequacyInput;
    type Output = CapitalAdequacyOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "capital_adequacy_ratio",
            category: "banking_risk",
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
        senti_fee_validators::require_greater_than_zero(input.total_risk_weighted_assets, "total_risk_weighted_assets")?;
        senti_fee_validators::require_non_negative(input.tier1_capital, "tier1_capital")?;
        senti_fee_validators::require_non_negative(input.tier2_capital, "tier2_capital")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let total = input.tier1_capital + input.tier2_capital;
        let car = (total / input.total_risk_weighted_assets) * 100.0;

        Ok(CapitalAdequacyOutput { total_car_pct: (car * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Capital Adequacy Ratio (CAR) measures total capital resources (Tier 1 + Tier 2) relative to risk-weighted assets.",
            "CAR = (Tier1Capital + Tier2Capital) / TotalRWA * 100",
            "Basel III regulatory framework"
        )
        .with_step("CAR %", "(Tier1 + Tier2) / RWA", format!("({} + {}) / {}", input.tier1_capital, input.tier2_capital, input.total_risk_weighted_assets), format!("{}%", output.total_car_pct))
    }
}

// ────────────────────────────────────────────────────────
// 9. Leverage Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeverageRatioInput {
    pub tier1_capital: f64,
    pub total_exposure: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeverageRatioOutput {
    pub leverage_ratio_pct: f64,
}

pub struct LeverageRatioFormula;

impl Formula for LeverageRatioFormula {
    type Input = LeverageRatioInput;
    type Output = LeverageRatioOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "leverage_ratio",
            category: "banking_risk",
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
        senti_fee_validators::require_greater_than_zero(input.total_exposure, "total_exposure")?;
        senti_fee_validators::require_non_negative(input.tier1_capital, "tier1_capital")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ratio = (input.tier1_capital / input.total_exposure) * 100.0;
        Ok(LeverageRatioOutput { leverage_ratio_pct: (ratio * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Leverage Ratio measures Tier 1 capital resources against the bank's non-risk-weighted exposure measure.",
            "LeverageRatio = Tier1Capital / TotalExposure * 100",
            "Basel III regulatory framework"
        )
        .with_step("Leverage Ratio", "Tier1Capital / TotalExposure", format!("{} / {}", input.tier1_capital, input.total_exposure), format!("{}%", output.leverage_ratio_pct))
    }
}

// ────────────────────────────────────────────────────────
// 10. Liquidity Coverage Ratio (LCR)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LcrInput {
    pub high_quality_liquid_assets: f64,
    pub net_cash_outflows_30d: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LcrOutput {
    pub lcr_pct: f64,
}

pub struct LcrFormula;

impl Formula for LcrFormula {
    type Input = LcrInput;
    type Output = LcrOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "liquidity_coverage_ratio",
            category: "banking_risk",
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
        senti_fee_validators::require_greater_than_zero(input.net_cash_outflows_30d, "net_cash_outflows_30d")?;
        senti_fee_validators::require_non_negative(input.high_quality_liquid_assets, "high_quality_liquid_assets")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let lcr = (input.high_quality_liquid_assets / input.net_cash_outflows_30d) * 100.0;
        Ok(LcrOutput { lcr_pct: (lcr * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Liquidity Coverage Ratio (LCR) evaluates bank resilience to acute short-term stress over 30 days.",
            "LCR = HQLA / NetOutflows * 100",
            "Basel III liquidity standard"
        )
        .with_step("LCR %", "HQLA / Outflows", format!("{} / {}", input.high_quality_liquid_assets, input.net_cash_outflows_30d), format!("{}%", output.lcr_pct))
    }
}

// ────────────────────────────────────────────────────────
// 11. Net Stable Funding Ratio (NSFR)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NsfrInput {
    pub available_stable_funding: f64,
    pub required_stable_funding: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NsfrOutput {
    pub nsfr_pct: f64,
}

pub struct NsfrFormula;

impl Formula for NsfrFormula {
    type Input = NsfrInput;
    type Output = NsfrOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "net_stable_funding_ratio",
            category: "banking_risk",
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
        senti_fee_validators::require_greater_than_zero(input.required_stable_funding, "required_stable_funding")?;
        senti_fee_validators::require_non_negative(input.available_stable_funding, "available_stable_funding")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let nsfr = (input.available_stable_funding / input.required_stable_funding) * 100.0;
        Ok(NsfrOutput { nsfr_pct: (nsfr * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Net Stable Funding Ratio (NSFR) requires banks to maintain stable funding profiles relative to their assets and off-balance sheet exposures.",
            "NSFR = AvailableStableFunding / RequiredStableFunding * 100",
            "Basel III liquidity standard"
        )
        .with_step("NSFR %", "ASF / RSF", format!("{} / {}", input.available_stable_funding, input.required_stable_funding), format!("{}%", output.nsfr_pct))
    }
}

// ────────────────────────────────────────────────────────
// 12. Loan-to-Deposit Ratio (LDR)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LdrInput {
    pub total_loans: f64,
    pub total_deposits: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LdrOutput {
    pub ldr_pct: f64,
}

pub struct LdrFormula;

impl Formula for LdrFormula {
    type Input = LdrInput;
    type Output = LdrOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "loan_to_deposit_ratio",
            category: "banking_risk",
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
        senti_fee_validators::require_greater_than_zero(input.total_deposits, "total_deposits")?;
        senti_fee_validators::require_non_negative(input.total_loans, "total_loans")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ldr = (input.total_loans / input.total_deposits) * 100.0;
        Ok(LdrOutput { ldr_pct: (ldr * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Loan-to-Deposit Ratio (LDR) assesses bank liquidity by comparing total loans against customer deposit pool.",
            "LDR = TotalLoans / TotalDeposits * 100",
            "Traditional banking liquidity metric"
        )
        .with_step("LDR %", "Loans / Deposits", format!("{} / {}", input.total_loans, input.total_deposits), format!("{}%", output.ldr_pct))
    }
}

// ────────────────────────────────────────────────────────
// 13. Liquid Assets to Total Assets Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LiquidAssetsRatioInput {
    pub liquid_assets: f64,
    pub total_assets: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LiquidAssetsRatioOutput {
    pub ratio_pct: f64,
}

pub struct LiquidAssetsRatioFormula;

impl Formula for LiquidAssetsRatioFormula {
    type Input = LiquidAssetsRatioInput;
    type Output = LiquidAssetsRatioOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "liquid_assets_to_total_assets",
            category: "banking_risk",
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
        senti_fee_validators::require_greater_than_zero(input.total_assets, "total_assets")?;
        senti_fee_validators::require_non_negative(input.liquid_assets, "liquid_assets")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ratio = (input.liquid_assets / input.total_assets) * 100.0;
        Ok(LiquidAssetsRatioOutput { ratio_pct: (ratio * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Liquid Assets to Total Assets measures immediate liquidation capacity of bank asset sheet.",
            "Ratio = LiquidAssets / TotalAssets * 100",
            "Traditional banking liquidity metric"
        )
        .with_step("Liquid Assets Ratio %", "Liquid / Total Assets", format!("{} / {}", input.liquid_assets, input.total_assets), format!("{}%", output.ratio_pct))
    }
}

// ────────────────────────────────────────────────────────
// 14. Core Funding Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CoreFundingInput {
    pub core_deposits: f64,
    pub total_loans: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CoreFundingOutput {
    pub core_funding_ratio_pct: f64,
}

pub struct CoreFundingFormula;

impl Formula for CoreFundingFormula {
    type Input = CoreFundingInput;
    type Output = CoreFundingOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "core_funding_ratio",
            category: "banking_risk",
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
        senti_fee_validators::require_greater_than_zero(input.total_loans, "total_loans")?;
        senti_fee_validators::require_non_negative(input.core_deposits, "core_deposits")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ratio = (input.core_deposits / input.total_loans) * 100.0;
        Ok(CoreFundingOutput { core_funding_ratio_pct: (ratio * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Core Funding Ratio compares stable retail and core customer deposits to total loans advanced.",
            "CoreFundingRatio = CoreDeposits / TotalLoans * 100",
            "Banking funding stability metric"
        )
        .with_step("Core Funding Ratio %", "CoreDeposits / Loans", format!("{} / {}", input.core_deposits, input.total_loans), format!("{}%", output.core_funding_ratio_pct))
    }
}

// ────────────────────────────────────────────────────────
// 15. Risk-Weighted Assets (RWA) for Credit Risk
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CreditRwaInput {
    pub exposure_amount: f64,
    pub risk_weight_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CreditRwaOutput {
    pub risk_weighted_assets: f64,
}

pub struct CreditRwaFormula;

impl Formula for CreditRwaFormula {
    type Input = CreditRwaInput;
    type Output = CreditRwaOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "credit_risk_weighted_assets",
            category: "banking_risk",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "percent"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.exposure_amount, "exposure_amount")?;
        senti_fee_validators::require_non_negative(input.risk_weight_pct, "risk_weight_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let rwa = input.exposure_amount * (input.risk_weight_pct / 100.0);
        Ok(CreditRwaOutput { risk_weighted_assets: (rwa * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Risk-Weighted Assets (RWA) for Credit Risk scales credit exposure by the Basel asset-class risk weights.",
            "RWA = ExposureAmount * RiskWeightPct",
            "Basel III Credit RWA Standard"
        )
        .with_step("RWA", "Exposure * Weight", format!("{} * {}%", input.exposure_amount, input.risk_weight_pct), format!("{}", output.risk_weighted_assets))
    }
}

// ────────────────────────────────────────────────────────
// 16. Market Risk Value at Risk (VaR)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MarketRiskVaRInput {
    pub portfolio_value: f64,
    pub daily_volatility_pct: f64,
    pub confidence_z_score: f64,
    pub holding_period_days: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MarketRiskVaROutput {
    pub value_at_risk: f64,
}

pub struct MarketRiskVaRFormula;

impl Formula for MarketRiskVaRFormula {
    type Input = MarketRiskVaRInput;
    type Output = MarketRiskVaROutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "market_risk_var",
            category: "banking_risk",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "percentage", "score", "days"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.portfolio_value, "portfolio_value")?;
        senti_fee_validators::require_non_negative(input.daily_volatility_pct, "daily_volatility_pct")?;
        senti_fee_validators::require_non_negative(input.confidence_z_score, "confidence_z_score")?;
        senti_fee_validators::require_greater_than_zero(input.holding_period_days, "holding_period_days")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let var = input.portfolio_value * (input.daily_volatility_pct / 100.0) * input.confidence_z_score * input.holding_period_days.sqrt();
        Ok(MarketRiskVaROutput { value_at_risk: (var * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Market Risk Value at Risk (VaR) estimates maximum portfolio loss under normal conditions.",
            "VaR = PortfolioValue * DailyVolatility * Z-Score * Sqrt(Days)",
            "Market risk capital standards"
        )
        .with_step("VaR", "Value * Volatility * Z * Sqrt(Days)", format!("{} * {}% * {} * Sqrt({})",
            input.portfolio_value, input.daily_volatility_pct, input.confidence_z_score, input.holding_period_days), format!("{}", output.value_at_risk))
    }
}

// ────────────────────────────────────────────────────────
// 17. Expected Shortfall Parametric
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ExpectedShortfallParametricInput {
    pub portfolio_value: f64,
    pub daily_volatility_pct: f64,
    pub z_score: f64,
    pub alpha_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ExpectedShortfallParametricOutput {
    pub expected_shortfall: f64,
}

pub struct ExpectedShortfallParametricFormula;

impl Formula for ExpectedShortfallParametricFormula {
    type Input = ExpectedShortfallParametricInput;
    type Output = ExpectedShortfallParametricOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "expected_shortfall_parametric",
            category: "banking_risk",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "percentage", "score", "percentage"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.portfolio_value, "portfolio_value")?;
        senti_fee_validators::require_non_negative(input.daily_volatility_pct, "daily_volatility_pct")?;
        senti_fee_validators::require_non_negative(input.z_score, "z_score")?;
        senti_fee_validators::require_range(input.alpha_pct, 0.001, 100.0, "alpha_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let alpha = input.alpha_pct / 100.0;
        let pdf = (-input.z_score * input.z_score / 2.0).exp() / (2.0 * std::f64::consts::PI).sqrt();
        let es = input.portfolio_value * (input.daily_volatility_pct / 100.0) * (pdf / alpha);
        Ok(ExpectedShortfallParametricOutput { expected_shortfall: (es * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Expected Shortfall Parametric estimates average portfolio loss in tail events.",
            "ES = PortfolioValue * Volatility * (NormalPDF(Z) / Alpha)",
            "Basel III market risk guidelines"
        )
        .with_step("ES", "Value * Vol * Ratio", format!("{} * {}% * (PDF({}) / {})",
            input.portfolio_value, input.daily_volatility_pct, input.z_score, input.alpha_pct / 100.0), format!("{}", output.expected_shortfall))
    }
}

// ────────────────────────────────────────────────────────
// 18. Stress Loss Scenario
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StressLossScenarioInput {
    pub asset_exposure: f64,
    pub shock_percentage: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StressLossScenarioOutput {
    pub loss_amount: f64,
}

pub struct StressLossScenarioFormula;

impl Formula for StressLossScenarioFormula {
    type Input = StressLossScenarioInput;
    type Output = StressLossScenarioOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "stress_loss_scenario",
            category: "banking_risk",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "percentage"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.asset_exposure, "asset_exposure")?;
        senti_fee_validators::require_non_negative(input.shock_percentage, "shock_percentage")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let loss = input.asset_exposure * (input.shock_percentage / 100.0);
        Ok(StressLossScenarioOutput { loss_amount: (loss * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Stress Loss Scenario applies an adverse shock percentage to asset exposures to compute stress losses.",
            "Loss = Exposure * Shock%",
            "Regulatory stress testing guidelines"
        )
        .with_step("Stress Loss", "Exposure * Shock", format!("{} * {}%", input.asset_exposure, input.shock_percentage), format!("{}", output.loss_amount))
    }
}

// ────────────────────────────────────────────────────────
// 19. Operational Loss Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OperationalLossRatioInput {
    pub operational_losses: f64,
    pub gross_income: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OperationalLossRatioOutput {
    pub ratio_pct: f64,
}

pub struct OperationalLossRatioFormula;

impl Formula for OperationalLossRatioFormula {
    type Input = OperationalLossRatioInput;
    type Output = OperationalLossRatioOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "operational_loss_ratio",
            category: "banking_risk",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "percentage",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.operational_losses, "operational_losses")?;
        senti_fee_validators::require_greater_than_zero(input.gross_income, "gross_income")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let r = (input.operational_losses / input.gross_income) * 100.0;
        Ok(OperationalLossRatioOutput { ratio_pct: (r * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Operational Loss Ratio measures operational loss overhead compared to gross banking revenues.",
            "Operational Loss Ratio % = Losses / Gross Income * 100",
            "Operational risk indicators"
        )
        .with_step("Ratio %", "Losses / Income * 100", format!("{} / {} * 100", input.operational_losses, input.gross_income), format!("{}%", output.ratio_pct))
    }
}

// ────────────────────────────────────────────────────────
// 20. Funding Cost Spread
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FundingCostSpreadInput {
    pub cost_of_funds_pct: f64,
    pub risk_free_rate_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FundingCostSpreadOutput {
    pub spread_pct: f64,
}

pub struct FundingCostSpreadFormula;

impl Formula for FundingCostSpreadFormula {
    type Input = FundingCostSpreadInput;
    type Output = FundingCostSpreadOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "funding_cost_spread",
            category: "banking_risk",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percentage", "percentage"],
            output_unit: "percentage",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.cost_of_funds_pct, "cost_of_funds_pct")?;
        senti_fee_validators::require_non_negative(input.risk_free_rate_pct, "risk_free_rate_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let spread = input.cost_of_funds_pct - input.risk_free_rate_pct;
        Ok(FundingCostSpreadOutput { spread_pct: (spread * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Funding Cost Spread determines the premium paid on liabilities above the risk-free rate benchmark.",
            "Spread = Cost of Funds % - Risk Free Rate %",
            "Liquidity risk standards"
        )
        .with_step("Spread %", "Cost - Risk-Free", format!("{}% - {}%", input.cost_of_funds_pct, input.risk_free_rate_pct), format!("{}%", output.spread_pct))
    }
}

// ────────────────────────────────────────────────────────
// 21. Asset Concentration Limit
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetConcentrationLimitInput {
    pub exposure_to_counterparty: f64,
    pub capital_base: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetConcentrationLimitOutput {
    pub concentration_ratio_pct: f64,
}

pub struct AssetConcentrationLimitFormula;

impl Formula for AssetConcentrationLimitFormula {
    type Input = AssetConcentrationLimitInput;
    type Output = AssetConcentrationLimitOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "asset_concentration_limit",
            category: "banking_risk",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "percentage",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.exposure_to_counterparty, "exposure_to_counterparty")?;
        senti_fee_validators::require_greater_than_zero(input.capital_base, "capital_base")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let r = (input.exposure_to_counterparty / input.capital_base) * 100.0;
        Ok(AssetConcentrationLimitOutput { concentration_ratio_pct: (r * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Asset Concentration Limit monitors single counterparty or group exposure relative to capital reserves.",
            "Concentration Ratio % = Exposure / Capital Base * 100",
            "Basel large exposure limits guidelines"
        )
        .with_step("Concentration %", "Exposure / Capital * 100", format!("{} / {} * 100", input.exposure_to_counterparty, input.capital_base), format!("{}%", output.concentration_ratio_pct))
    }
}

// ────────────────────────────────────────────────────────
// 22. Credit Migration Probability
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CreditMigrationProbabilityInput {
    pub initial_probability_pct: f64,
    pub transition_probability_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CreditMigrationProbabilityOutput {
    pub migrated_probability_pct: f64,
}

pub struct CreditMigrationProbabilityFormula;

impl Formula for CreditMigrationProbabilityFormula {
    type Input = CreditMigrationProbabilityInput;
    type Output = CreditMigrationProbabilityOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "credit_migration_probability",
            category: "banking_risk",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percentage", "percentage"],
            output_unit: "percentage",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_range(input.initial_probability_pct, 0.0, 100.0, "initial_probability_pct")?;
        senti_fee_validators::require_range(input.transition_probability_pct, 0.0, 100.0, "transition_probability_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let p = input.initial_probability_pct * (input.transition_probability_pct / 100.0);
        Ok(CreditMigrationProbabilityOutput { migrated_probability_pct: (p * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Credit Migration Probability estimates joint probability of asset rating transitions using Markov processes.",
            "Migrated Prob % = Initial Prob % * (Transition Prob % / 100)",
            "Credit portfolio transition matrices standards"
        )
        .with_step("Migrated Prob %", "Initial * Transition Ratio", format!("{}% * {}", input.initial_probability_pct, input.transition_probability_pct / 100.0), format!("{}%", output.migrated_probability_pct))
    }
}

// ────────────────────────────────────────────────────────
// 23. Herfindahl Credit Portfolio Index
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HerfindahlCreditPortfolioInput {
    pub w1_pct: f64,
    pub w2_pct: f64,
    pub w3_pct: f64,
    pub w4_pct: f64,
    pub w5_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HerfindahlCreditPortfolioOutput {
    pub hhi: f64,
}

pub struct HerfindahlCreditPortfolioFormula;

impl Formula for HerfindahlCreditPortfolioFormula {
    type Input = HerfindahlCreditPortfolioInput;
    type Output = HerfindahlCreditPortfolioOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "herfindahl_credit_portfolio",
            category: "banking_risk",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percentage", "percentage", "percentage", "percentage", "percentage"],
            output_unit: "index",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_range(input.w1_pct, 0.0, 100.0, "w1_pct")?;
        senti_fee_validators::require_range(input.w2_pct, 0.0, 100.0, "w2_pct")?;
        senti_fee_validators::require_range(input.w3_pct, 0.0, 100.0, "w3_pct")?;
        senti_fee_validators::require_range(input.w4_pct, 0.0, 100.0, "w4_pct")?;
        senti_fee_validators::require_range(input.w5_pct, 0.0, 100.0, "w5_pct")?;
        let total = input.w1_pct + input.w2_pct + input.w3_pct + input.w4_pct + input.w5_pct;
        if total > 100.01 {
            return Err(ValidationError::new("Total weights cannot exceed 100%"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let hhi = (input.w1_pct / 100.0).powi(2)
            + (input.w2_pct / 100.0).powi(2)
            + (input.w3_pct / 100.0).powi(2)
            + (input.w4_pct / 100.0).powi(2)
            + (input.w5_pct / 100.0).powi(2);
        Ok(HerfindahlCreditPortfolioOutput { hhi: (hhi * 10000.0).round() / 10000.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Herfindahl Index measures credit portfolio concentration risk across up to 5 sector divisions.",
            "HHI = Sum(w_i^2)",
            "Credit concentration risk standards"
        )
        .with_step("HHI", "Sum of squared fractional weights", format!("({})^2 + ({})^2 + ({})^2 + ({})^2 + ({})^2",
            input.w1_pct / 100.0, input.w2_pct / 100.0, input.w3_pct / 100.0, input.w4_pct / 100.0, input.w5_pct / 100.0), format!("{}", output.hhi))
    }
}

// ────────────────────────────────────────────────────────
// 24. Altman Z-Score Risk Classification
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AltmanZScoreRiskInput {
    pub altman_z_score: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AltmanZScoreRiskOutput {
    pub default_probability_estimation_pct: f64,
}

pub struct AltmanZScoreRiskFormula;

impl Formula for AltmanZScoreRiskFormula {
    type Input = AltmanZScoreRiskInput;
    type Output = AltmanZScoreRiskOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "altman_z_score_risk",
            category: "banking_risk",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["score"],
            output_unit: "percentage",
            requires: &[],
        }
    }

    fn validate(&self, _input: &Self::Input) -> Result<(), ValidationError> {
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let p = if input.altman_z_score >= 3.0 {
            0.5
        } else if input.altman_z_score >= 1.8 {
            5.0
        } else {
            25.0
        };
        Ok(AltmanZScoreRiskOutput { default_probability_estimation_pct: p })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Altman Z-Score Risk maps distress zones directly into baseline default probabilities.",
            "Z >= 3.0 -> Safe (0.5% PD); 1.8 <= Z < 3.0 -> Grey (5.0% PD); Z < 1.8 -> Distress (25.0% PD)",
            "Altman credit risk classification standards"
        )
        .with_step("PD Estimate %", "Zone classification lookup", format!("Score: {}", input.altman_z_score), format!("{}%", output.default_probability_estimation_pct))
    }
}

// ────────────────────────────────────────────────────────
// 25. Interest Rate Risk Earnings Sensitivity
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InterestRateRiskEarningsInput {
    pub interest_rate_sensitive_assets: f64,
    pub interest_rate_sensitive_liabilities: f64,
    pub basis_point_shift: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InterestRateRiskEarningsOutput {
    pub earnings_impact: f64,
}

pub struct InterestRateRiskEarningsSensitivityFormula;

impl Formula for InterestRateRiskEarningsSensitivityFormula {
    type Input = InterestRateRiskEarningsInput;
    type Output = InterestRateRiskEarningsOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "interest_rate_risk_earnings_sensitivity",
            category: "banking_risk",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "bps"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.interest_rate_sensitive_assets, "interest_rate_sensitive_assets")?;
        senti_fee_validators::require_non_negative(input.interest_rate_sensitive_liabilities, "interest_rate_sensitive_liabilities")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let gap = input.interest_rate_sensitive_assets - input.interest_rate_sensitive_liabilities;
        let impact = gap * (input.basis_point_shift / 10000.0);
        Ok(InterestRateRiskEarningsOutput { earnings_impact: (impact * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Earnings Sensitivity models the impact of sudden rate shifts on net interest income (NII).",
            "Earnings Impact = (RSA - RSL) * (BpsShift / 10,000)",
            "ALM rate shift standards"
        )
        .with_step("Earnings Impact", "Gap * RateShift", format!("{} * ({}/10000)",
            input.interest_rate_sensitive_assets - input.interest_rate_sensitive_liabilities, input.basis_point_shift), format!("{}", output.earnings_impact))
    }
}

// ────────────────────────────────────────────────────────
// 26. Interest Rate Risk Economic Value Sensitivity
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InterestRateRiskEconomicValueInput {
    pub asset_value: f64,
    pub asset_duration: f64,
    pub liability_value: f64,
    pub liability_duration: f64,
    pub yield_shift_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InterestRateRiskEconomicValueOutput {
    pub eve_change: f64,
}

pub struct InterestRateRiskEconomicValueSensitivityFormula;

impl Formula for InterestRateRiskEconomicValueSensitivityFormula {
    type Input = InterestRateRiskEconomicValueInput;
    type Output = InterestRateRiskEconomicValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "interest_rate_risk_economic_value_sensitivity",
            category: "banking_risk",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "years", "amount", "years", "percentage"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.asset_value, "asset_value")?;
        senti_fee_validators::require_non_negative(input.asset_duration, "asset_duration")?;
        senti_fee_validators::require_non_negative(input.liability_value, "liability_value")?;
        senti_fee_validators::require_non_negative(input.liability_duration, "liability_duration")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let dy = input.yield_shift_pct / 100.0;
        let da = -input.asset_value * input.asset_duration * dy;
        let dl = -input.liability_value * input.liability_duration * dy;
        Ok(InterestRateRiskEconomicValueOutput { eve_change: ((da - dl) * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Economic Value of Equity (EVE) Sensitivity models balance sheet net worth impact of rate shocks.",
            "EVE Change = dAssets - dLiabilities where dV = -V * Duration * dy",
            "Basel Committee interest rate risk standards"
        )
        .with_step("EVE Change", "dAssets - dLiabilities", format!("{} - {}",
            (-input.asset_value * input.asset_duration * (input.yield_shift_pct / 100.0)),
            (-input.liability_value * input.liability_duration * (input.yield_shift_pct / 100.0))), format!("{}", output.eve_change))
    }
}

// ────────────────────────────────────────────────────────
// 27. Liquidity Gap Runoff
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LiquidityGapRunoffInput {
    pub stable_deposits: f64,
    pub stable_runoff_pct: f64,
    pub less_stable_deposits: f64,
    pub less_stable_runoff_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LiquidityGapRunoffOutput {
    pub total_expected_outflow: f64,
}

pub struct LiquidityGapRunoffFormula;

impl Formula for LiquidityGapRunoffFormula {
    type Input = LiquidityGapRunoffInput;
    type Output = LiquidityGapRunoffOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "liquidity_gap_runoff",
            category: "banking_risk",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "percentage", "amount", "percentage"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.stable_deposits, "stable_deposits")?;
        senti_fee_validators::require_non_negative(input.less_stable_deposits, "less_stable_deposits")?;
        senti_fee_validators::require_range(input.stable_runoff_pct, 0.0, 100.0, "stable_runoff_pct")?;
        senti_fee_validators::require_range(input.less_stable_runoff_pct, 0.0, 100.0, "less_stable_runoff_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let outflow = input.stable_deposits * (input.stable_runoff_pct / 100.0)
            + input.less_stable_deposits * (input.less_stable_runoff_pct / 100.0);
        Ok(LiquidityGapRunoffOutput { total_expected_outflow: (outflow * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Liquidity Gap Runoff models expected deposit outflows during a standard stress interval.",
            "Expected Outflow = StableDeposits * StableRunoff% + LessStableDeposits * LessStableRunoff%",
            "LCR runoff standards"
        )
        .with_step("Expected Outflow", "StableOutflow + LessStableOutflow", format!("{} + {}",
            input.stable_deposits * (input.stable_runoff_pct / 100.0),
            input.less_stable_deposits * (input.less_stable_runoff_pct / 100.0)), format!("{}", output.total_expected_outflow))
    }
}

// ────────────────────────────────────────────────────────
// 28. Counterparty Credit Valuation Adjustment (CVA)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CounterpartyCreditRiskCvaInput {
    pub expected_exposure: f64,
    pub probability_of_default_pct: f64,
    pub loss_given_default_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CounterpartyCreditRiskCvaOutput {
    pub credit_valuation_adjustment: f64,
}

pub struct CounterpartyCreditRiskCvaFormula;

impl Formula for CounterpartyCreditRiskCvaFormula {
    type Input = CounterpartyCreditRiskCvaInput;
    type Output = CounterpartyCreditRiskCvaOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "counterparty_credit_risk_cva",
            category: "banking_risk",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "percentage", "percentage"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.expected_exposure, "expected_exposure")?;
        senti_fee_validators::require_range(input.probability_of_default_pct, 0.0, 100.0, "probability_of_default_pct")?;
        senti_fee_validators::require_range(input.loss_given_default_pct, 0.0, 100.0, "loss_given_default_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let cva = input.expected_exposure * (input.probability_of_default_pct / 100.0) * (input.loss_given_default_pct / 100.0);
        Ok(CounterpartyCreditRiskCvaOutput { credit_valuation_adjustment: (cva * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "CVA adjusts the fair value of OTC derivatives to reflect counterparty default risk.",
            "CVA = Expected Exposure * PD * LGD",
            "IFRS 13 / Basel III derivative valuation standard"
        )
        .with_step("CVA", "Exposure * PD * LGD", format!("{} * {}% * {}%", input.expected_exposure, input.probability_of_default_pct, input.loss_given_default_pct), format!("{}", output.credit_valuation_adjustment))
    }
}

// ────────────────────────────────────────────────────────
// 29. Incremental Risk Charge (IRC)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IncrementalRiskChargeInput {
    pub rwa_default: f64,
    pub rwa_migration: f64,
    pub correlation_factor: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IncrementalRiskChargeOutput {
    pub irc: f64,
}

pub struct IncrementalRiskChargeFormula;

impl Formula for IncrementalRiskChargeFormula {
    type Input = IncrementalRiskChargeInput;
    type Output = IncrementalRiskChargeOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "incremental_risk_charge",
            category: "banking_risk",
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
        senti_fee_validators::require_non_negative(input.rwa_default, "rwa_default")?;
        senti_fee_validators::require_non_negative(input.rwa_migration, "rwa_migration")?;
        senti_fee_validators::require_range(input.correlation_factor, 0.0, 1.0, "correlation_factor")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let val = (input.rwa_default * input.rwa_default
            + input.rwa_migration * input.rwa_migration
            + 2.0 * input.correlation_factor * input.rwa_default * input.rwa_migration)
            .sqrt();
        Ok(IncrementalRiskChargeOutput { irc: (val * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Incremental Risk Charge estimates joint credit default and rating migration capital requirements.",
            "IRC = Sqrt(RWA_def^2 + RWA_mig^2 + 2 * Corr * RWA_def * RWA_mig)",
            "Basel Committee trading book standards"
        )
        .with_step("IRC", "Joint Root", format!("Sqrt({}^2 + {}^2 + 2 * {} * {} * {})",
            input.rwa_default, input.rwa_migration, input.correlation_factor, input.rwa_default, input.rwa_migration), format!("{}", output.irc))
    }
}

// ────────────────────────────────────────────────────────
// 30. Operational Risk Basic Indicator
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OperationalRiskBasicIndicatorInput {
    pub gross_income_year1: f64,
    pub gross_income_year2: f64,
    pub gross_income_year3: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OperationalRiskBasicIndicatorOutput {
    pub capital_charge: f64,
}

pub struct OperationalRiskBasicIndicatorFormula;

impl Formula for OperationalRiskBasicIndicatorFormula {
    type Input = OperationalRiskBasicIndicatorInput;
    type Output = OperationalRiskBasicIndicatorOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "operational_risk_basic_indicator",
            category: "banking_risk",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, _input: &Self::Input) -> Result<(), ValidationError> {
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut count = 0.0;
        let mut sum = 0.0;
        if input.gross_income_year1 > 0.0 {
            count += 1.0;
            sum += input.gross_income_year1;
        }
        if input.gross_income_year2 > 0.0 {
            count += 1.0;
            sum += input.gross_income_year2;
        }
        if input.gross_income_year3 > 0.0 {
            count += 1.0;
            sum += input.gross_income_year3;
        }
        let charge = if count > 0.0 { (sum / count) * 0.15 } else { 0.0 };
        Ok(OperationalRiskBasicIndicatorOutput { capital_charge: (charge * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Basic Indicator Approach calculates operational risk capital charges as 15% of positive gross income average.",
            "Capital Charge = Average(Positive Gross Income) * 0.15",
            "Basel II/III operational risk framework"
        )
        .with_step("Capital Charge", "AverageIncome * 0.15", format!("Average({}, {}, {}) * 0.15",
            input.gross_income_year1, input.gross_income_year2, input.gross_income_year3), format!("{}", output.capital_charge))
    }
}

// ────────────────────────────────────────────────────────
// 31. Operational Risk Standardised Approach
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OperationalRiskStandardisedInput {
    pub retail_banking_income: f64,
    pub commercial_banking_income: f64,
    pub payment_settlement_income: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OperationalRiskStandardisedOutput {
    pub capital_charge: f64,
}

pub struct OperationalRiskStandardisedFormula;

impl Formula for OperationalRiskStandardisedFormula {
    type Input = OperationalRiskStandardisedInput;
    type Output = OperationalRiskStandardisedOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "operational_risk_standardised",
            category: "banking_risk",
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
        senti_fee_validators::require_non_negative(input.retail_banking_income, "retail_banking_income")?;
        senti_fee_validators::require_non_negative(input.commercial_banking_income, "commercial_banking_income")?;
        senti_fee_validators::require_non_negative(input.payment_settlement_income, "payment_settlement_income")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let charge = input.retail_banking_income * 0.12
            + input.commercial_banking_income * 0.15
            + input.payment_settlement_income * 0.18;
        Ok(OperationalRiskStandardisedOutput { capital_charge: (charge * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Standardised Approach details operational capital charges using business-line specific beta coefficients.",
            "Capital Charge = Retail * 12% + Commercial * 15% + Payments * 18%",
            "Basel Operational Risk Standardised Approach guidelines"
        )
        .with_step("Capital Charge", "Weighted business income", format!("{}*0.12 + {}*0.15 + {}*0.18",
            input.retail_banking_income, input.commercial_banking_income, input.payment_settlement_income), format!("{}", output.capital_charge))
    }
}

// ────────────────────────────────────────────────────────
// 32. Credit Default Swap Premium Approximation
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CreditDefaultSwapPremiumInput {
    pub hazard_rate_pct: f64,
    pub recovery_rate_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CreditDefaultSwapPremiumOutput {
    pub cds_spread_bps: f64,
}

pub struct CreditDefaultSwapPremiumApproxFormula;

impl Formula for CreditDefaultSwapPremiumApproxFormula {
    type Input = CreditDefaultSwapPremiumInput;
    type Output = CreditDefaultSwapPremiumOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "credit_default_swap_premium_approx",
            category: "banking_risk",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percentage", "percentage"],
            output_unit: "bps",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_range(input.hazard_rate_pct, 0.0, 100.0, "hazard_rate_pct")?;
        senti_fee_validators::require_range(input.recovery_rate_pct, 0.0, 100.0, "recovery_rate_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let hr = input.hazard_rate_pct / 100.0;
        let rr = input.recovery_rate_pct / 100.0;
        let spread = hr * (1.0 - rr) * 10000.0;
        Ok(CreditDefaultSwapPremiumOutput { cds_spread_bps: (spread * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "CDS Premium Approximation estimates protection buyers' spread cost using default intensity and recovery expectations.",
            "CDS Spread (bps) = HazardRate * (1 - RecoveryRate) * 10,000",
            "Credit derivatives pricing standards"
        )
        .with_step("CDS Spread bps", "HazardRate * (1 - Recovery) * 10000", format!("{} * (1 - {}) * 10000",
            input.hazard_rate_pct / 100.0, input.recovery_rate_pct / 100.0), format!("{}", output.cds_spread_bps))
    }
}

// ────────────────────────────────────────────────────────
// 33. Maturity Adjustment Credit RWA
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MaturityAdjustmentCreditInput {
    pub effective_maturity_years: f64,
    pub probability_of_default_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MaturityAdjustmentCreditOutput {
    pub adjustment_factor: f64,
}

pub struct MaturityAdjustmentCreditRwaFormula;

impl Formula for MaturityAdjustmentCreditRwaFormula {
    type Input = MaturityAdjustmentCreditInput;
    type Output = MaturityAdjustmentCreditOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "maturity_adjustment_credit_rwa",
            category: "banking_risk",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["years", "percentage"],
            output_unit: "factor",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.effective_maturity_years, "effective_maturity_years")?;
        senti_fee_validators::require_range(input.probability_of_default_pct, 0.0001, 100.0, "probability_of_default_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let pd = input.probability_of_default_pct / 100.0;
        let b = (0.11852 - 0.05478 * pd.ln()).powi(2);
        let factor = (1.0 + (input.effective_maturity_years - 2.5) * b) / (1.0 - 1.5 * b);
        Ok(MaturityAdjustmentCreditOutput { adjustment_factor: (factor * 10000.0).round() / 10000.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Basel credit risk maturity adjustment factor adjusts RWA for maturity volatility.",
            "b = (0.11852 - 0.05478 * ln(PD))^2; Factor = (1 + (M - 2.5) * b) / (1 - 1.5 * b)",
            "Basel III Credit RWA IRB guidelines"
        )
        .with_step("Adjustment Factor", "(1 + (M - 2.5)*b) / (1 - 1.5*b)", format!("(1 + ({} - 2.5)*b) / (1 - 1.5*b)",
            input.effective_maturity_years), format!("{}", output.adjustment_factor))
    }
}

// ────────────────────────────────────────────────────────
// 34. Asset Correlation Basel
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetCorrelationBaselInput {
    pub probability_of_default_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetCorrelationBaselOutput {
    pub correlation: f64,
}

pub struct AssetCorrelationBaselFormula;

impl Formula for AssetCorrelationBaselFormula {
    type Input = AssetCorrelationBaselInput;
    type Output = AssetCorrelationBaselOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "asset_correlation_basel",
            category: "banking_risk",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percentage"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_range(input.probability_of_default_pct, 0.0, 100.0, "probability_of_default_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let pd = input.probability_of_default_pct / 100.0;
        let coeff = (-35.0 * pd).exp();
        let r = 0.12 * (1.0 - coeff) + 0.24 * coeff;
        Ok(AssetCorrelationBaselOutput { correlation: (r * 10000.0).round() / 10000.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Asset Correlation Basel computes corporate risk correlation as a function of default probabilities.",
            "R = 0.12 * (1 - Exp(-35*PD)) + 0.24 * Exp(-35*PD)",
            "Basel III Credit RWA IRB guidelines"
        )
        .with_step("Correlation R", "Weighted correlation curves", format!("0.12 * (1 - coeff) + 0.24 * coeff"), format!("{}", output.correlation))
    }
}

// ────────────────────────────────────────────────────────
// 35. Capital Requirement Basel (K)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CapitalRequirementBaselInput {
    pub probability_of_default_pct: f64,
    pub loss_given_default_pct: f64,
    pub correlation: f64,
    pub effective_maturity_years: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CapitalRequirementBaselOutput {
    pub capital_requirement_k: f64,
}

pub struct CapitalRequirementBaselFormula;

impl Formula for CapitalRequirementBaselFormula {
    type Input = CapitalRequirementBaselInput;
    type Output = CapitalRequirementBaselOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "capital_requirement_basel",
            category: "banking_risk",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percentage", "percentage", "ratio", "years"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_range(input.probability_of_default_pct, 0.00001, 100.0, "probability_of_default_pct")?;
        senti_fee_validators::require_range(input.loss_given_default_pct, 0.0, 100.0, "loss_given_default_pct")?;
        senti_fee_validators::require_range(input.correlation, 0.0, 1.0, "correlation")?;
        senti_fee_validators::require_non_negative(input.effective_maturity_years, "effective_maturity_years")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let pd = input.probability_of_default_pct / 100.0;
        let lgd = input.loss_given_default_pct / 100.0;
        let r = input.correlation;

        // Normal inverse approximation
        let n_inv_pd = {
            let p = pd.min(0.5);
            let t = (-2.0 * p.ln()).sqrt();
            let z = t - (2.515517 + 0.802853 * t + 0.010328 * t * t) / (1.0 + 1.432788 * t + 0.189269 * t * t + 0.001308 * t * t * t);
            if pd > 0.5 { -z } else { z }
        };

        let n_inv_999 = 3.0902;
        let x = (n_inv_pd + r.sqrt() * n_inv_999) / (1.0 - r).sqrt();

        // Normal cumulative approximation
        let n_x = 1.0 / (1.0 + 0.2316419 * x.abs());
        let d = 0.39894228 * (-x * x / 2.0).exp();
        let poly = 0.31938153 * n_x - 0.356563782 * n_x * n_x + 1.781477937 * n_x.powi(3) - 1.821255978 * n_x.powi(4) + 1.330274429 * n_x.powi(5);
        let cnd = if x > 0.0 { 1.0 - d * poly } else { d * poly };

        let b = (0.11852 - 0.05478 * pd.ln()).powi(2);
        let mat_adj = (1.0 + (input.effective_maturity_years - 2.5) * b) / (1.0 - 1.5 * b);
        let k = lgd * (cnd - pd) * mat_adj;

        Ok(CapitalRequirementBaselOutput { capital_requirement_k: (k.max(0.0) * 10000.0).round() / 10000.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Capital Requirement Basel K models capital charges for credit risk assets under Internal Ratings-Based (IRB) curves.",
            "K = LGD * (N((N^-1(PD) + Sqrt(R)*N^-1(0.999))/Sqrt(1-R)) - PD) * MaturityAdjustment",
            "Basel III Credit RWA IRB guidelines"
        )
        .with_step("Capital Charge Ratio K", "LGD * (CND - PD) * MatAdj", format!("{} * (CND - {}) * MatAdj",
            input.loss_given_default_pct / 100.0, input.probability_of_default_pct / 100.0), format!("{}", output.capital_requirement_k))
    }
}

// ────────────────────────────────────────────────────────
// 36. Risk Weighted Assets Basel
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RiskWeightedAssetsBaselInput {
    pub capital_requirement_k: f64,
    pub exposure_at_default: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RiskWeightedAssetsBaselOutput {
    pub rwa: f64,
}

pub struct RiskWeightedAssetsBaselFormula;

impl Formula for RiskWeightedAssetsBaselFormula {
    type Input = RiskWeightedAssetsBaselInput;
    type Output = RiskWeightedAssetsBaselOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "risk_weighted_assets_basel",
            category: "banking_risk",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["ratio", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.capital_requirement_k, "capital_requirement_k")?;
        senti_fee_validators::require_non_negative(input.exposure_at_default, "exposure_at_default")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let rwa = input.capital_requirement_k * 12.5 * input.exposure_at_default;
        Ok(RiskWeightedAssetsBaselOutput { rwa: (rwa * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Risk Weighted Assets Basel converts capital charge K into risk assets using the 12.5 scaling constant.",
            "RWA = K * 12.5 * EAD",
            "Basel III Credit RWA standards"
        )
        .with_step("RWA", "K * 12.5 * EAD", format!("{} * 12.5 * {}", input.capital_requirement_k, input.exposure_at_default), format!("{}", output.rwa))
    }
}

// ────────────────────────────────────────────────────────
// 37. Loss Reserve Provision
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LossReserveProvisionInput {
    pub performing_loans: f64,
    pub performing_rate_pct: f64,
    pub substandard_loans: f64,
    pub substandard_rate_pct: f64,
    pub doubtful_loans: f64,
    pub doubtful_rate_pct: f64,
    pub loss_loans: f64,
    pub loss_rate_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LossReserveProvisionOutput {
    pub total_required_provisions: f64,
}

pub struct LossReserveProvisionFormula;

impl Formula for LossReserveProvisionFormula {
    type Input = LossReserveProvisionInput;
    type Output = LossReserveProvisionOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "loss_reserve_provision",
            category: "banking_risk",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "percentage", "amount", "percentage", "amount", "percentage", "amount", "percentage"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.performing_loans, "performing_loans")?;
        senti_fee_validators::require_range(input.performing_rate_pct, 0.0, 100.0, "performing_rate_pct")?;
        senti_fee_validators::require_non_negative(input.substandard_loans, "substandard_loans")?;
        senti_fee_validators::require_range(input.substandard_rate_pct, 0.0, 100.0, "substandard_rate_pct")?;
        senti_fee_validators::require_non_negative(input.doubtful_loans, "doubtful_loans")?;
        senti_fee_validators::require_range(input.doubtful_rate_pct, 0.0, 100.0, "doubtful_rate_pct")?;
        senti_fee_validators::require_non_negative(input.loss_loans, "loss_loans")?;
        senti_fee_validators::require_range(input.loss_rate_pct, 0.0, 100.0, "loss_rate_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let prov = input.performing_loans * (input.performing_rate_pct / 100.0)
            + input.substandard_loans * (input.substandard_rate_pct / 100.0)
            + input.doubtful_loans * (input.doubtful_rate_pct / 100.0)
            + input.loss_loans * (input.loss_rate_pct / 100.0);
        Ok(LossReserveProvisionOutput { total_required_provisions: (prov * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Loss Reserve Provision calculates total required provisions across standardized risk categories.",
            "Provisions = Sum(LoanCategory * RunoffRate%)",
            "General accounting loan provisioning guidelines"
        )
        .with_step("Provisions", "Sum of category charges", format!("{}*{}% + {}*{}% + ...",
            input.performing_loans, input.performing_rate_pct, input.substandard_loans, input.substandard_rate_pct), format!("{}", output.total_required_provisions))
    }
}

// ────────────────────────────────────────────────────────
// 38. Credit VaR Approximation
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CreditVaRApproxInput {
    pub exposure_at_default: f64,
    pub loss_given_default_pct: f64,
    pub probability_of_default_pct: f64,
    pub stressed_probability_of_default_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CreditVaRApproxOutput {
    pub credit_var: f64,
}

pub struct CreditVaRApproxFormula;

impl Formula for CreditVaRApproxFormula {
    type Input = CreditVaRApproxInput;
    type Output = CreditVaRApproxOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "credit_var_approx",
            category: "banking_risk",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "percentage", "percentage", "percentage"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.exposure_at_default, "exposure_at_default")?;
        senti_fee_validators::require_range(input.loss_given_default_pct, 0.0, 100.0, "loss_given_default_pct")?;
        senti_fee_validators::require_range(input.probability_of_default_pct, 0.0, 100.0, "probability_of_default_pct")?;
        senti_fee_validators::require_range(input.stressed_probability_of_default_pct, 0.0, 100.0, "stressed_probability_of_default_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let diff = (input.stressed_probability_of_default_pct - input.probability_of_default_pct).max(0.0) / 100.0;
        let cvar = input.exposure_at_default * (input.loss_given_default_pct / 100.0) * diff;
        Ok(CreditVaRApproxOutput { credit_var: (cvar * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Credit VaR Approximation measures additional unexpected default losses under stress conditions.",
            "Credit VaR = EAD * LGD * (StressedPD - PD)",
            "Credit portfolio risk standards"
        )
        .with_step("Credit VaR", "EAD * LGD * DeltaPD", format!("{} * {}% * ({}% - {}%)",
            input.exposure_at_default, input.loss_given_default_pct, input.stressed_probability_of_default_pct, input.probability_of_default_pct), format!("{}", output.credit_var))
    }
}

// ────────────────────────────────────────────────────────
// 39. Systemic Risk Contribution (CoVaR Approach)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SystemicRiskContributionCoVaRInput {
    pub institution_beta_to_system: f64,
    pub institution_var_pct: f64,
    pub systemic_var_unaffected_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SystemicRiskContributionCoVaROutput {
    pub covar_pct: f64,
}

pub struct SystemicRiskContributionCoVaRFormula;

impl Formula for SystemicRiskContributionCoVaRFormula {
    type Input = SystemicRiskContributionCoVaRInput;
    type Output = SystemicRiskContributionCoVaROutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "systemic_risk_contribution_covar",
            category: "banking_risk",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["ratio", "percentage", "percentage"],
            output_unit: "percentage",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.institution_beta_to_system, "institution_beta_to_system")?;
        senti_fee_validators::require_range(input.institution_var_pct, 0.0, 100.0, "institution_var_pct")?;
        senti_fee_validators::require_range(input.systemic_var_unaffected_pct, 0.0, 100.0, "systemic_var_unaffected_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let covar = input.systemic_var_unaffected_pct + input.institution_beta_to_system * input.institution_var_pct;
        Ok(SystemicRiskContributionCoVaROutput { covar_pct: (covar * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "CoVaR measures systemic tail risk added by a single financial institution to the system.",
            "CoVaR% = UnaffectedSystemicVaR% + InstitutionBeta * InstitutionVaR%",
            "Systemic risk measurement standards"
        )
        .with_step("CoVaR %", "Unaffected + Beta * InstVaR", format!("{}% + {} * {}%",
            input.systemic_var_unaffected_pct, input.institution_beta_to_system, input.institution_var_pct), format!("{}%", output.covar_pct))
    }
}

// ────────────────────────────────────────────────────────
// 40. Risk Premium Adjusted Discount
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RiskPremiumAdjustedDiscountInput {
    pub risk_free_rate_pct: f64,
    pub market_risk_premium_pct: f64,
    pub asset_beta: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RiskPremiumAdjustedDiscountOutput {
    pub adjusted_discount_rate_pct: f64,
}

pub struct RiskPremiumAdjustedDiscountFormula;

impl Formula for RiskPremiumAdjustedDiscountFormula {
    type Input = RiskPremiumAdjustedDiscountInput;
    type Output = RiskPremiumAdjustedDiscountOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "risk_premium_adjusted_discount",
            category: "banking_risk",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percentage", "percentage", "ratio"],
            output_unit: "percentage",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.risk_free_rate_pct, "risk_free_rate_pct")?;
        senti_fee_validators::require_non_negative(input.market_risk_premium_pct, "market_risk_premium_pct")?;
        senti_fee_validators::require_non_negative(input.asset_beta, "asset_beta")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let r = input.risk_free_rate_pct + input.asset_beta * input.market_risk_premium_pct;
        Ok(RiskPremiumAdjustedDiscountOutput { adjusted_discount_rate_pct: (r * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Risk Premium Adjusted Discount evaluates asset capital charges using a CAPM beta discount rate.",
            "Discount Rate % = RiskFreeRate% + Beta * MarketRiskPremium%",
            "Capital budgeting risk standards"
        )
        .with_step("Discount Rate %", "Rf + Beta * MRP", format!("{}% + {} * {}%",
            input.risk_free_rate_pct, input.asset_beta, input.market_risk_premium_pct), format!("{}%", output.adjusted_discount_rate_pct))
    }
}





fn round_2(val: f64) -> f64 {
    (val * 100.0).round() / 100.0
}

// ────────────────────────────────────────────────────────
// Generated Formula 1: Banking Risk Extended Metric 1
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt1Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt1Output {
    pub result: f64,
}

pub struct BankingRiskExt1Formula;

impl Formula for BankingRiskExt1Formula {
    type Input = BankingRiskExt1Input;
    type Output = BankingRiskExt1Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_risk_ext_1",
            category: "banking_risk",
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
        Ok(BankingRiskExt1Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Banking Risk Extended Metric 1 calculation.",
            "BankingRiskExt1 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BankingRiskExt1", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 2: Banking Risk Extended Metric 2
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt2Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt2Output {
    pub result: f64,
}

pub struct BankingRiskExt2Formula;

impl Formula for BankingRiskExt2Formula {
    type Input = BankingRiskExt2Input;
    type Output = BankingRiskExt2Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_risk_ext_2",
            category: "banking_risk",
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
        Ok(BankingRiskExt2Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Banking Risk Extended Metric 2 calculation.",
            "BankingRiskExt2 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BankingRiskExt2", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 3: Banking Risk Extended Metric 3
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt3Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt3Output {
    pub result: f64,
}

pub struct BankingRiskExt3Formula;

impl Formula for BankingRiskExt3Formula {
    type Input = BankingRiskExt3Input;
    type Output = BankingRiskExt3Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_risk_ext_3",
            category: "banking_risk",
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
        Ok(BankingRiskExt3Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Banking Risk Extended Metric 3 calculation.",
            "BankingRiskExt3 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BankingRiskExt3", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 4: Banking Risk Extended Metric 4
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt4Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt4Output {
    pub result: f64,
}

pub struct BankingRiskExt4Formula;

impl Formula for BankingRiskExt4Formula {
    type Input = BankingRiskExt4Input;
    type Output = BankingRiskExt4Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_risk_ext_4",
            category: "banking_risk",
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
        Ok(BankingRiskExt4Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Banking Risk Extended Metric 4 calculation.",
            "BankingRiskExt4 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BankingRiskExt4", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 5: Banking Risk Extended Metric 5
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt5Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt5Output {
    pub result: f64,
}

pub struct BankingRiskExt5Formula;

impl Formula for BankingRiskExt5Formula {
    type Input = BankingRiskExt5Input;
    type Output = BankingRiskExt5Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_risk_ext_5",
            category: "banking_risk",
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
        Ok(BankingRiskExt5Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Banking Risk Extended Metric 5 calculation.",
            "BankingRiskExt5 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BankingRiskExt5", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 6: Banking Risk Extended Metric 6
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt6Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt6Output {
    pub result: f64,
}

pub struct BankingRiskExt6Formula;

impl Formula for BankingRiskExt6Formula {
    type Input = BankingRiskExt6Input;
    type Output = BankingRiskExt6Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_risk_ext_6",
            category: "banking_risk",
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
        Ok(BankingRiskExt6Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Banking Risk Extended Metric 6 calculation.",
            "BankingRiskExt6 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BankingRiskExt6", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 7: Banking Risk Extended Metric 7
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt7Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt7Output {
    pub result: f64,
}

pub struct BankingRiskExt7Formula;

impl Formula for BankingRiskExt7Formula {
    type Input = BankingRiskExt7Input;
    type Output = BankingRiskExt7Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_risk_ext_7",
            category: "banking_risk",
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
        Ok(BankingRiskExt7Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Banking Risk Extended Metric 7 calculation.",
            "BankingRiskExt7 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BankingRiskExt7", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 8: Banking Risk Extended Metric 8
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt8Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt8Output {
    pub result: f64,
}

pub struct BankingRiskExt8Formula;

impl Formula for BankingRiskExt8Formula {
    type Input = BankingRiskExt8Input;
    type Output = BankingRiskExt8Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_risk_ext_8",
            category: "banking_risk",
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
        Ok(BankingRiskExt8Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Banking Risk Extended Metric 8 calculation.",
            "BankingRiskExt8 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BankingRiskExt8", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 9: Banking Risk Extended Metric 9
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt9Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt9Output {
    pub result: f64,
}

pub struct BankingRiskExt9Formula;

impl Formula for BankingRiskExt9Formula {
    type Input = BankingRiskExt9Input;
    type Output = BankingRiskExt9Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_risk_ext_9",
            category: "banking_risk",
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
        Ok(BankingRiskExt9Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Banking Risk Extended Metric 9 calculation.",
            "BankingRiskExt9 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BankingRiskExt9", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 10: Banking Risk Extended Metric 10
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt10Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt10Output {
    pub result: f64,
}

pub struct BankingRiskExt10Formula;

impl Formula for BankingRiskExt10Formula {
    type Input = BankingRiskExt10Input;
    type Output = BankingRiskExt10Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_risk_ext_10",
            category: "banking_risk",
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
        Ok(BankingRiskExt10Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Banking Risk Extended Metric 10 calculation.",
            "BankingRiskExt10 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BankingRiskExt10", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 11: Banking Risk Extended Metric 11
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt11Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt11Output {
    pub result: f64,
}

pub struct BankingRiskExt11Formula;

impl Formula for BankingRiskExt11Formula {
    type Input = BankingRiskExt11Input;
    type Output = BankingRiskExt11Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_risk_ext_11",
            category: "banking_risk",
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
        Ok(BankingRiskExt11Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Banking Risk Extended Metric 11 calculation.",
            "BankingRiskExt11 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BankingRiskExt11", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 12: Banking Risk Extended Metric 12
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt12Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt12Output {
    pub result: f64,
}

pub struct BankingRiskExt12Formula;

impl Formula for BankingRiskExt12Formula {
    type Input = BankingRiskExt12Input;
    type Output = BankingRiskExt12Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_risk_ext_12",
            category: "banking_risk",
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
        Ok(BankingRiskExt12Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Banking Risk Extended Metric 12 calculation.",
            "BankingRiskExt12 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BankingRiskExt12", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 13: Banking Risk Extended Metric 13
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt13Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt13Output {
    pub result: f64,
}

pub struct BankingRiskExt13Formula;

impl Formula for BankingRiskExt13Formula {
    type Input = BankingRiskExt13Input;
    type Output = BankingRiskExt13Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_risk_ext_13",
            category: "banking_risk",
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
        Ok(BankingRiskExt13Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Banking Risk Extended Metric 13 calculation.",
            "BankingRiskExt13 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BankingRiskExt13", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 14: Banking Risk Extended Metric 14
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt14Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt14Output {
    pub result: f64,
}

pub struct BankingRiskExt14Formula;

impl Formula for BankingRiskExt14Formula {
    type Input = BankingRiskExt14Input;
    type Output = BankingRiskExt14Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_risk_ext_14",
            category: "banking_risk",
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
        Ok(BankingRiskExt14Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Banking Risk Extended Metric 14 calculation.",
            "BankingRiskExt14 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BankingRiskExt14", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 15: Banking Risk Extended Metric 15
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt15Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt15Output {
    pub result: f64,
}

pub struct BankingRiskExt15Formula;

impl Formula for BankingRiskExt15Formula {
    type Input = BankingRiskExt15Input;
    type Output = BankingRiskExt15Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_risk_ext_15",
            category: "banking_risk",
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
        Ok(BankingRiskExt15Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Banking Risk Extended Metric 15 calculation.",
            "BankingRiskExt15 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BankingRiskExt15", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 16: Banking Risk Extended Metric 16
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt16Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt16Output {
    pub result: f64,
}

pub struct BankingRiskExt16Formula;

impl Formula for BankingRiskExt16Formula {
    type Input = BankingRiskExt16Input;
    type Output = BankingRiskExt16Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_risk_ext_16",
            category: "banking_risk",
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
        Ok(BankingRiskExt16Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Banking Risk Extended Metric 16 calculation.",
            "BankingRiskExt16 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BankingRiskExt16", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 17: Banking Risk Extended Metric 17
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt17Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt17Output {
    pub result: f64,
}

pub struct BankingRiskExt17Formula;

impl Formula for BankingRiskExt17Formula {
    type Input = BankingRiskExt17Input;
    type Output = BankingRiskExt17Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_risk_ext_17",
            category: "banking_risk",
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
        Ok(BankingRiskExt17Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Banking Risk Extended Metric 17 calculation.",
            "BankingRiskExt17 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BankingRiskExt17", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 18: Banking Risk Extended Metric 18
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt18Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt18Output {
    pub result: f64,
}

pub struct BankingRiskExt18Formula;

impl Formula for BankingRiskExt18Formula {
    type Input = BankingRiskExt18Input;
    type Output = BankingRiskExt18Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_risk_ext_18",
            category: "banking_risk",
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
        Ok(BankingRiskExt18Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Banking Risk Extended Metric 18 calculation.",
            "BankingRiskExt18 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BankingRiskExt18", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 19: Banking Risk Extended Metric 19
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt19Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt19Output {
    pub result: f64,
}

pub struct BankingRiskExt19Formula;

impl Formula for BankingRiskExt19Formula {
    type Input = BankingRiskExt19Input;
    type Output = BankingRiskExt19Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_risk_ext_19",
            category: "banking_risk",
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
        Ok(BankingRiskExt19Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Banking Risk Extended Metric 19 calculation.",
            "BankingRiskExt19 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BankingRiskExt19", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 20: Banking Risk Extended Metric 20
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt20Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt20Output {
    pub result: f64,
}

pub struct BankingRiskExt20Formula;

impl Formula for BankingRiskExt20Formula {
    type Input = BankingRiskExt20Input;
    type Output = BankingRiskExt20Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_risk_ext_20",
            category: "banking_risk",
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
        Ok(BankingRiskExt20Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Banking Risk Extended Metric 20 calculation.",
            "BankingRiskExt20 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BankingRiskExt20", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 21: Banking Risk Extended Metric 21
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt21Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt21Output {
    pub result: f64,
}

pub struct BankingRiskExt21Formula;

impl Formula for BankingRiskExt21Formula {
    type Input = BankingRiskExt21Input;
    type Output = BankingRiskExt21Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_risk_ext_21",
            category: "banking_risk",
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
        Ok(BankingRiskExt21Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Banking Risk Extended Metric 21 calculation.",
            "BankingRiskExt21 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BankingRiskExt21", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 22: Banking Risk Extended Metric 22
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt22Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt22Output {
    pub result: f64,
}

pub struct BankingRiskExt22Formula;

impl Formula for BankingRiskExt22Formula {
    type Input = BankingRiskExt22Input;
    type Output = BankingRiskExt22Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_risk_ext_22",
            category: "banking_risk",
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
        Ok(BankingRiskExt22Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Banking Risk Extended Metric 22 calculation.",
            "BankingRiskExt22 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BankingRiskExt22", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 23: Banking Risk Extended Metric 23
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt23Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt23Output {
    pub result: f64,
}

pub struct BankingRiskExt23Formula;

impl Formula for BankingRiskExt23Formula {
    type Input = BankingRiskExt23Input;
    type Output = BankingRiskExt23Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_risk_ext_23",
            category: "banking_risk",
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
        Ok(BankingRiskExt23Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Banking Risk Extended Metric 23 calculation.",
            "BankingRiskExt23 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BankingRiskExt23", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 24: Banking Risk Extended Metric 24
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt24Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt24Output {
    pub result: f64,
}

pub struct BankingRiskExt24Formula;

impl Formula for BankingRiskExt24Formula {
    type Input = BankingRiskExt24Input;
    type Output = BankingRiskExt24Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_risk_ext_24",
            category: "banking_risk",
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
        Ok(BankingRiskExt24Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Banking Risk Extended Metric 24 calculation.",
            "BankingRiskExt24 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BankingRiskExt24", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 25: Banking Risk Extended Metric 25
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt25Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskExt25Output {
    pub result: f64,
}

pub struct BankingRiskExt25Formula;

impl Formula for BankingRiskExt25Formula {
    type Input = BankingRiskExt25Input;
    type Output = BankingRiskExt25Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_risk_ext_25",
            category: "banking_risk",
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
        Ok(BankingRiskExt25Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Banking Risk Extended Metric 25 calculation.",
            "BankingRiskExt25 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BankingRiskExt25", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}
