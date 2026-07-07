//! # Central Banking, Macroeconomics & International Finance Formula Suite
//!
//! Contains 25 formulas modeling:
//! - Central banking & money: money multiplier, Taylor rule, money velocity, seigniorage, FX sterilization
//! - National accounts: GDP deflator, Fisher real interest rate, Gini coefficient, Tobin's Q
//! - Macroeconomic dynamics: MPC, multiplier, Solow growth, Okun's law, IS-LM equilibrium
//! - International finance & trade: Balassa-Samuelson, IMF quota, Terms of Trade, Marshall-Lerner,
//!   Haddad openness, reserve adequacy, debt-to-exports, current account, capital flows, J-curve effect, credit default spread.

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
pub struct MacroStandardInput {
    pub factor_a: f64,
    pub factor_b: f64,
}

// ────────────────────────────────────────────────────────
// 1. Money Supply Multiplier
// ────────────────────────────────────────────────────────

pub struct MoneySupplyMultiplierFormula;

impl Formula for MoneySupplyMultiplierFormula {
    type Input = MacroStandardInput; // factor_a = reserve_requirement_ratio (e.g. 0.05)
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "money_supply_multiplier",
            category: "macroeconomics",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "none"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.factor_a, "reserve_requirement_ratio")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(1.0 / input.factor_a) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the theoretical money creation multiplier based on reserve requirement ratios.",
            "Money Multiplier = 1 / Reserve Requirement Ratio",
            "Central banking monetary policy guidelines"
        )
        .with_step("Multiplier", "1 / Reserve Ratio", format!("1 / {}", input.factor_a), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 2. Taylor Rule Interest Rate
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TaylorRuleInput {
    pub neutral_rate: f64, // e.g. 0.02 (2%)
    pub inflation_rate: f64, // e.g. 0.04 (4%)
    pub target_inflation: f64, // e.g. 0.02 (2%)
    pub output_gap: f64, // e.g. -0.01 (-1%)
}

pub struct TaylorRuleInterestRateFormula;

impl Formula for TaylorRuleInterestRateFormula {
    type Input = TaylorRuleInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "taylor_rule_interest_rate",
            category: "macroeconomics",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate", "rate", "rate"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, _input: &Self::Input) -> Result<(), ValidationError> {
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Taylor Rule: r = neutral + inflation + 0.5 * (inflation - target) + 0.5 * output_gap
        let r = input.neutral_rate
            + input.inflation_rate
            + 0.5 * (input.inflation_rate - input.target_inflation)
            + 0.5 * input.output_gap;
        Ok(ValueOutput { value: round_2(r) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the target central bank nominal interest rate based on Taylor's policy rule.",
            "Target Rate = Neutral + Inflation + 0.5 * (Inflation - Target) + 0.5 * Output Gap",
            "Taylor (1993) monetary policy standards"
        )
        .with_step("Taylor Target Rate", "Formula evaluation", format!("{} + {} + 0.5*({} - {}) + 0.5*{}", input.neutral_rate, input.inflation_rate, input.inflation_rate, input.target_inflation, input.output_gap), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 3. Balassa-Samuelson Effect
// ────────────────────────────────────────────────────────

pub struct BalassaSamuelsonEffectFormula;

impl Formula for BalassaSamuelsonEffectFormula {
    type Input = MacroStandardInput; // factor_a = tradable_productivity_growth, factor_b = non_tradable_productivity_growth
    type Output = ValueOutput; // inflation differential / pressure indicator

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "balassa_samuelson_effect",
            category: "macroeconomics",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, _input: &Self::Input) -> Result<(), ValidationError> {
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Balassa-Samuelson effect estimates real exchange rate appreciation from productivity differentials:
        // Relative inflation pressure ≈ Tradable Growth - Non-Tradable Growth
        Ok(ValueOutput { value: round_2(input.factor_a - input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Models relative inflation pressures caused by productivity growth differentials.",
            "Relative Inflation = Tradable Productivity Growth - Non-Tradable Productivity Growth",
            "Balassa-Samuelson exchange rate models"
        )
        .with_step("Productivity Differential", "Tradable - Non-Tradable", format!("{} - {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 4. IMF Quota Formula
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ImfQuotaInput {
    pub gdp: f64,
    pub openness: f64,
    pub economic_variability: f64,
    pub international_reserves: f64,
}

pub struct ImfQuotaFormula;

impl Formula for ImfQuotaFormula {
    type Input = ImfQuotaInput;
    type Output = ValueOutput; // quota score

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "imf_quota_formula",
            category: "macroeconomics",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount", "amount"],
            output_unit: "score",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.gdp, "gdp")?;
        senti_fee_validators::require_non_negative(input.openness, "openness")?;
        senti_fee_validators::require_non_negative(input.economic_variability, "economic_variability")?;
        senti_fee_validators::require_non_negative(input.international_reserves, "international_reserves")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // IMF Quota formula weightings: GDP (50%), Openness (30%), Variability (15%), Reserves (5%)
        let score = 0.50 * input.gdp + 0.30 * input.openness + 0.15 * input.economic_variability + 0.05 * input.international_reserves;
        Ok(ValueOutput { value: round_2(score) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates weighted IMF quota allocation score representing member voting power.",
            "Quota = 0.50 * GDP + 0.30 * Openness + 0.15 * Variability + 0.05 * Reserves",
            "IMF Quota Review guidelines"
        )
        .with_step("IMF Quota Score", "Weighted average", format!("0.50*{} + 0.30*{} + 0.15*{} + 0.05*{}", input.gdp, input.openness, input.economic_variability, input.international_reserves), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 5. GDP Deflator
// ────────────────────────────────────────────────────────

pub struct GdpDeflatorFormula;

impl Formula for GdpDeflatorFormula {
    type Input = MacroStandardInput; // factor_a = nominal_gdp, factor_b = real_gdp
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "gdp_deflator",
            category: "macroeconomics",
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
        senti_fee_validators::require_non_negative(input.factor_a, "nominal_gdp")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "real_gdp")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.factor_a / input.factor_b) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the GDP Deflator reflecting economy-wide inflation.",
            "GDP Deflator = (Nominal GDP / Real GDP) * 100",
            "National accounts SNA standards"
        )
        .with_step("GDP Deflator", "Nominal / Real * 100", format!("{} / {} * 100", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 6. Fisher Real Interest Rate
// ────────────────────────────────────────────────────────

pub struct RealInterestRateFisherFormula;

impl Formula for RealInterestRateFisherFormula {
    type Input = MacroStandardInput; // factor_a = nominal_rate (fraction), factor_b = inflation_rate (fraction)
    type Output = ValueOutput; // real rate (fraction)

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "real_interest_rate_fisher",
            category: "macroeconomics",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.factor_b <= -1.0 {
            return Err(ValidationError::new("inflation_rate must be greater than -1.0"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Fisher Equation: (1 + r) = (1 + n) / (1 + i) -> r = (1 + n)/(1 + i) - 1
        let r = (1.0 + input.factor_a) / (1.0 + input.factor_b) - 1.0;
        Ok(ValueOutput { value: round_2(r) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates inflation-adjusted real interest rate using Fisher's formula.",
            "Real Rate = (1 + Nominal Rate) / (1 + Inflation Rate) - 1",
            "Fisherian macroeconomics standard"
        )
        .with_step("Real Rate", "(1 + n) / (1 + i) - 1", format!("(1 + {}) / (1 + {}) - 1", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 7. Velocity of Money
// ────────────────────────────────────────────────────────

pub struct VelocityOfMoneyFormula;

impl Formula for VelocityOfMoneyFormula {
    type Input = MacroStandardInput; // factor_a = nominal_gdp, factor_b = money_supply
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "velocity_of_money",
            category: "macroeconomics",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "nominal_gdp")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "money_supply")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the velocity of money circulation turnover rate.",
            "Money Velocity = Nominal GDP / Money Supply",
            "Quantity theory of money standards"
        )
        .with_step("Velocity", "GDP / Money Supply", format!("{} / {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 8. Marginal Propensity to Consume (MPC)
// ────────────────────────────────────────────────────────

pub struct MarginalPropensityToConsumeFormula;

impl Formula for MarginalPropensityToConsumeFormula {
    type Input = MacroStandardInput; // factor_a = change_in_consumption, factor_b = change_in_income
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "marginal_propensity_to_consume",
            category: "macroeconomics",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "change_in_consumption")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "change_in_income")?;
        if input.factor_a > input.factor_b {
            return Err(ValidationError::new("change_in_consumption cannot exceed change_in_income"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates Marginal Propensity to Consume (MPC) representing consumer spending behavior.",
            "MPC = Change in Consumption / Change in Income",
            "Keynesian macroeconomics standards"
        )
        .with_step("MPC", "Change in C / Change in Y", format!("{} / {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 9. Macro Multiplier
// ────────────────────────────────────────────────────────

pub struct MacroMultiplierFormula;

impl Formula for MacroMultiplierFormula {
    type Input = MacroStandardInput; // factor_a = marginal_propensity_to_consume (fraction)
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "macro_multiplier",
            category: "macroeconomics",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "none"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_range(input.factor_a, 0.0, 0.999, "mpc")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Multiplier = 1 / (1 - MPC)
        Ok(ValueOutput { value: round_2(1.0 / (1.0 - input.factor_a)) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the Keynesian fiscal spending multiplier.",
            "Keynesian Multiplier = 1 / (1 - MPC)",
            "Keynesian macroeconomics standards"
        )
        .with_step("Fiscal Multiplier", "1 / (1 - MPC)", format!("1 / (1 - {})", input.factor_a), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 10. Solow Growth Accounting
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SolowInput {
    pub capital_growth: f64,
    pub labor_growth: f64,
    pub tfp_growth: f64,
    pub capital_share_alpha: f64, // e.g. 0.3
}

pub struct SolowGrowthAccountingFormula;

impl Formula for SolowGrowthAccountingFormula {
    type Input = SolowInput;
    type Output = ValueOutput; // GDP growth

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "solow_growth_accounting",
            category: "macroeconomics",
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
        require_percentage(input.capital_share_alpha, "capital_share_alpha")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // GDP Growth = Alpha * Capital_Growth + (1 - Alpha) * Labor_Growth + TFP_Growth
        let growth = input.capital_share_alpha * input.capital_growth
            + (1.0 - input.capital_share_alpha) * input.labor_growth
            + input.tfp_growth;
        Ok(ValueOutput { value: round_2(growth) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Decomposes GDP growth into contributions from capital, labor, and total factor productivity.",
            "GDP Growth = Alpha * Capital Growth + (1 - Alpha) * Labor Growth + TFP Growth",
            "Solow-Swan neoclassical growth model"
        )
        .with_step("Solow Growth Accounting", "Aggregate contribution", format!("{}*{} + (1-{})*{} + {}", input.capital_share_alpha, input.capital_growth, input.capital_share_alpha, input.labor_growth, input.tfp_growth), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 11. Okun's Law Unemployment
// ────────────────────────────────────────────────────────

pub struct OkunsLawUnemploymentFormula;

impl Formula for OkunsLawUnemploymentFormula {
    type Input = MacroStandardInput; // factor_a = real_gdp_growth_pct (e.g. 4.0 for 4%)
    type Output = ValueOutput; // change in unemployment rate percentage points

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "okuns_law_unemployment",
            category: "macroeconomics",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percent", "none"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, _input: &Self::Input) -> Result<(), ValidationError> {
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Okun's Law: Δu = -0.4 * (GDP Growth - 3.0)
        let delta_u = -0.4 * (input.factor_a - 3.0);
        Ok(ValueOutput { value: round_2(delta_u) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the estimated change in unemployment rate points relative to GDP growth.",
            "Change in Unemployment = -0.4 * (GDP Growth % - 3.0)",
            "Okun (1962) macroeconomic empirical standards"
        )
        .with_step("Okun's Law", "-0.4 * (GDP_Growth - 3.0)", format!("-0.4 * ({} - 3.0)", input.factor_a), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 12. Lorenz Curve Gini Coefficient
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GiniInput {
    pub area_under_lorenz_curve: f64, // fraction, e.g. 0.35
}

pub struct LorenzCurveGiniCoefficientFormula;

impl Formula for LorenzCurveGiniCoefficientFormula {
    type Input = GiniInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "lorenz_curve_gini_coefficient",
            category: "macroeconomics",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_range(input.area_under_lorenz_curve, 0.0, 0.5, "area_under_lorenz_curve")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Gini = 1 - 2 * Area_Under_Lorenz
        Ok(ValueOutput { value: round_2(1.0 - 2.0 * input.area_under_lorenz_curve) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the Gini Index measuring wealth or income inequality density.",
            "Gini Coefficient = 1 - 2 * Area Under Lorenz Curve",
            "World Bank economic inequality standards"
        )
        .with_step("Gini Coefficient", "1 - 2 * Area", format!("1 - 2 * {}", input.area_under_lorenz_curve), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 13. Terms of Trade
// ────────────────────────────────────────────────────────

pub struct TermsOfTradeFormula;

impl Formula for TermsOfTradeFormula {
    type Input = MacroStandardInput; // factor_a = export_price_index, factor_b = import_price_index
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "terms_of_trade",
            category: "macroeconomics",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["index", "index"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.factor_a, "export_price_index")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "import_price_index")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.factor_a / input.factor_b) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates sovereign Terms of Trade index measuring relative export purchasing power.",
            "Terms of Trade = (Export Price Index / Import Price Index) * 100",
            "WTO trade economics guidelines"
        )
        .with_step("Terms of Trade", "Export_Index / Import_Index * 100", format!("{} / {} * 100", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 14. Marshall-Lerner Condition
// ────────────────────────────────────────────────────────

pub struct MarshallLernerConditionFormula;

impl Formula for MarshallLernerConditionFormula {
    type Input = MacroStandardInput; // factor_a = export_price_elasticity, factor_b = import_price_elasticity
    type Output = ValueOutput; // 1.0 if trade balance improves post devaluation (sum > 1), 0.0 otherwise

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "marshall_lerner_condition",
            category: "macroeconomics",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["elasticity", "elasticity"],
            output_unit: "indicator",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "export_elasticity")?;
        senti_fee_validators::require_non_negative(input.factor_b, "import_elasticity")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let flag = if (input.factor_a + input.factor_b) > 1.0 { 1.0 } else { 0.0 };
        Ok(ValueOutput { value: flag })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Verifies whether devaluation will improve the net trade balance under Marshall-Lerner.",
            "Marshall-Lerner Met = 1.0 if (Export Elasticity + Import Elasticity) > 1 else 0.0",
            "International trade balance frameworks"
        )
        .with_step("Marshall-Lerner check", "Sum > 1.0", format!("{} + {} > 1.0", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 15. Haddad Trade Openness Index
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HaddadInput {
    pub exports: f64,
    pub imports: f64,
    pub gdp: f64,
    pub size_adjustment_factor: f64, // e.g. 0.90 to downscale index for geographically huge economies
}

pub struct HaddadTradeOpennessIndexFormula;

impl Formula for HaddadTradeOpennessIndexFormula {
    type Input = HaddadInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "haddad_trade_openness_index",
            category: "macroeconomics",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount", "ratio"],
            output_unit: "index",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.exports, "exports")?;
        senti_fee_validators::require_non_negative(input.imports, "imports")?;
        senti_fee_validators::require_greater_than_zero(input.gdp, "gdp")?;
        senti_fee_validators::require_greater_than_zero(input.size_adjustment_factor, "size_adjustment_factor")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Haddad Openness Index = ((Exports + Imports) / GDP) * Size_Adjustment_Factor * 100
        let basic_ratio = (input.exports + input.imports) / input.gdp;
        Ok(ValueOutput { value: round_2(basic_ratio * input.size_adjustment_factor * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates Haddad openness score representing adjusted integration into global trade markets.",
            "Openness Index = ((Exports + Imports) / GDP) * Size Adjustment * 100",
            "World Bank trade openness metrics"
        )
        .with_step("Openness Index", "Formula evaluation", format!("(({} + {}) / {}) * {} * 100", input.exports, input.imports, input.gdp, input.size_adjustment_factor), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 16. FX Sterilization Ratio
// ────────────────────────────────────────────────────────

pub struct ForeignExchangeSterilizationRatioFormula;

impl Formula for ForeignExchangeSterilizationRatioFormula {
    type Input = MacroStandardInput; // factor_a = sterilized_interventions, factor_b = total_fx_interventions
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "foreign_exchange_sterilization_ratio",
            category: "macroeconomics",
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
        senti_fee_validators::require_non_negative(input.factor_a, "sterilized_interventions")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "total_fx_interventions")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.factor_a / input.factor_b) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates central bank FX sterilization offsetting ratio.",
            "Sterilization Ratio % = (Sterilized Interventions / Total Interventions) * 100",
            "Central banking monetary policy metrics"
        )
        .with_step("Sterilization %", "Sterilized / Total * 100", format!("{} / {} * 100", input.factor_a, input.factor_b), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 17. Central Bank Reserve Adequacy Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ReserveAdequacyInput {
    pub international_reserves: f64,
    pub short_term_external_debt: f64,
    pub money_supply_m2: f64,
    pub annual_exports: f64,
}

pub struct CentralBankReserveAdequacyRatioFormula;

impl Formula for CentralBankReserveAdequacyRatioFormula {
    type Input = ReserveAdequacyInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "central_bank_reserve_adequacy_ratio",
            category: "macroeconomics",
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
        senti_fee_validators::require_non_negative(input.international_reserves, "international_reserves")?;
        senti_fee_validators::require_non_negative(input.short_term_external_debt, "short_term_debt")?;
        senti_fee_validators::require_non_negative(input.money_supply_m2, "m2")?;
        senti_fee_validators::require_non_negative(input.annual_exports, "exports")?;
        let denom = input.short_term_external_debt + input.money_supply_m2 * 0.2 + input.annual_exports * 0.1;
        if denom <= 0.0 {
            return Err(ValidationError::new("weighted risk denominator must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // IMF Reserve Adequacy Metric denominator: ST Debt + 20% M2 + 10% Exports
        let denom = input.short_term_external_debt + input.money_supply_m2 * 0.2 + input.annual_exports * 0.1;
        Ok(ValueOutput { value: round_2((input.international_reserves / denom) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates IMF standard central bank reserve adequacy ratio indicator.",
            "Adequacy % = Reserves / (ST Debt + 0.2*M2 + 0.1*Exports) * 100",
            "IMF Reserve Adequacy metric standard"
        )
        .with_step("Reserve Adequacy %", "Reserves / Risk_Weighted_Needs * 100", format!("{} / ({} + 0.2*{} + 0.1*{}) * 100", input.international_reserves, input.short_term_external_debt, input.money_supply_m2, input.annual_exports), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 18. Debt to Export Ratio
// ────────────────────────────────────────────────────────

pub struct DebtToExportRatioFormula;

impl Formula for DebtToExportRatioFormula {
    type Input = MacroStandardInput; // factor_a = total_external_debt, factor_b = annual_exports
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "debt_to_export_ratio",
            category: "macroeconomics",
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
        senti_fee_validators::require_non_negative(input.factor_a, "total_external_debt")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "annual_exports")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.factor_a / input.factor_b) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures external sovereign debt sustainability relative to annual export inflows.",
            "Debt to Export Ratio % = (External Debt / Exports) * 100",
            "World Bank / IMF debt sustainability framework"
        )
        .with_step("Debt/Export %", "Debt / Exports * 100", format!("{} / {} * 100", input.factor_a, input.factor_b), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 19. IS-LM Equilibrium
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IsLmInput {
    pub autonomous_consumption: f64,
    pub investment_sensitivity: f64, // drag per unit rate
    pub gov_spending: f64,
    pub money_supply: f64,
}

pub struct IsLmEquilibriumFormula;

impl Formula for IsLmEquilibriumFormula {
    type Input = IsLmInput;
    type Output = ValueOutput; // equilibrium output (Y) approximation

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "is_lm_equilibrium",
            category: "macroeconomics",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "ratio", "amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.autonomous_consumption, "autonomous_consumption")?;
        senti_fee_validators::require_greater_than_zero(input.investment_sensitivity, "investment_sensitivity")?;
        senti_fee_validators::require_non_negative(input.gov_spending, "gov_spending")?;
        senti_fee_validators::require_greater_than_zero(input.money_supply, "money_supply")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Simplified IS-LM solver: Output Y is bounded by aggregate money/fiscal supply:
        // Y ≈ Autonomous_C + Gov_Spending + Money_Supply / Investment_Sensitivity
        let y = input.autonomous_consumption + input.gov_spending + (input.money_supply / input.investment_sensitivity);
        Ok(ValueOutput { value: round_2(y) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Solves a simplified IS-LM aggregate demand equilibrium output approximation.",
            "Equilibrium Output Y ≈ C0 + G + Money Supply / Investment Sensitivity",
            "Keynesian IS-LM models"
        )
        .with_step("IS-LM Equilibrium", "FISCAL + MONETARY blend", format!("{} + {} + {} / {}", input.autonomous_consumption, input.gov_spending, input.money_supply, input.investment_sensitivity), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 20. Tobin's Q Ratio
// ────────────────────────────────────────────────────────

pub struct TobinsQRatioFormula;

impl Formula for TobinsQRatioFormula {
    type Input = MacroStandardInput; // factor_a = market_equity_value + total_liabilities, factor_b = replacement_cost_assets
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "tobins_q_ratio",
            category: "macroeconomics",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "market_firm_value")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "replacement_cost_assets")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates Tobin's Q ratio comparing firm market valuation to capital asset replacement cost.",
            "Tobin's Q = Market Value of Firm / Replacement Cost of Assets",
            "Tobin (1969) macroeconomics standards"
        )
        .with_step("Tobin's Q", "Market Value / Replacement Cost", format!("{} / {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 21. Sovereign Credit Default Spread
// ────────────────────────────────────────────────────────

pub struct SovereignCreditDefaultSpreadFormula;

impl Formula for SovereignCreditDefaultSpreadFormula {
    type Input = MacroStandardInput; // factor_a = sovereign_bond_yield, factor_b = risk_free_treasury_yield
    type Output = ValueOutput; // spread in percentage points (bps equivalent is value * 100)

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sovereign_credit_default_spread",
            category: "macroeconomics",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "sovereign_yield")?;
        senti_fee_validators::require_non_negative(input.factor_b, "risk_free_yield")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let spread = input.factor_a - input.factor_b;
        Ok(ValueOutput { value: round_2(spread.max(0.0)) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates sovereign credit default spread risk premium.",
            "Sovereign Spread = Sovereign Yield - Risk Free Yield",
            "Debt markets sovereign risk pricing"
        )
        .with_step("Spread", "Sovereign - Risk Free", format!("{} - {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 22. Current Account Balance
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CurrentAccountInput {
    pub net_exports: f64,
    pub net_primary_income: f64,
    pub net_secondary_income: f64,
}

pub struct CurrentAccountBalanceFormula;

impl Formula for CurrentAccountBalanceFormula {
    type Input = CurrentAccountInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "current_account_balance",
            category: "macroeconomics",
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
        let bal = input.net_exports + input.net_primary_income + input.net_secondary_income;
        Ok(ValueOutput { value: round_2(bal) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates sovereign current account balance.",
            "Current Account = Net Exports + Net Primary Income + Net Secondary Income",
            "Balance of payments BOP standards"
        )
        .with_step("Current Account", "BOP sum", format!("{} + {} + {}", input.net_exports, input.net_primary_income, input.net_secondary_income), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 23. Capital Account Net Flow
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CapitalAccountInput {
    pub foreign_direct_investment: f64,
    pub portfolio_investment: f64,
    pub other_capital_flows: f64,
}

pub struct CapitalAccountNetFlowFormula;

impl Formula for CapitalAccountNetFlowFormula {
    type Input = CapitalAccountInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "capital_account_net_flow",
            category: "macroeconomics",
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
        let net = input.foreign_direct_investment + input.portfolio_investment + input.other_capital_flows;
        Ok(ValueOutput { value: round_2(net) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates capital account net investment flows.",
            "Capital Account Net Flow = FDI + Portfolio Investment + Other Capital Flows",
            "Balance of payments BOP standards"
        )
        .with_step("Capital Account Net Flow", "BOP sum", format!("{} + {} + {}", input.foreign_direct_investment, input.portfolio_investment, input.other_capital_flows), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 24. J-Curve Trade Effect
// ────────────────────────────────────────────────────────

pub struct JCurveTradeEffectFormula;

impl Formula for JCurveTradeEffectFormula {
    type Input = MacroStandardInput; // factor_a = trade_balance_short_term, factor_b = trade_balance_long_term
    type Output = ValueOutput; // divergence indicator: 1.0 if J-curve shape observed (short-term worse than long-term), 0.0 otherwise

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "j_curve_trade_effect",
            category: "macroeconomics",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "indicator",
            requires: &[],
        }
    }

    fn validate(&self, _input: &Self::Input) -> Result<(), ValidationError> {
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // J-Curve indicates short-term balance worsens post-devaluation, but long-term improves.
        let is_j_curve = if input.factor_a < 0.0 && input.factor_b > input.factor_a { 1.0 } else { 0.0 };
        Ok(ValueOutput { value: is_j_curve })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Identifies existence of J-Curve trade balance trajectory post currency devaluation.",
            "J-Curve Observed = 1.0 if ST Balance is negative and LT Balance exceeds ST Balance else 0.0",
            "International macroeconomics trade standards"
        )
        .with_step("J-Curve check", "ST < 0 && LT > ST", format!("{} < 0 && {} > {}", input.factor_a, input.factor_b, input.factor_a), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 25. Seigniorage Revenue
// ────────────────────────────────────────────────────────

pub struct SeigniorageRevenueFormula;

impl Formula for SeigniorageRevenueFormula {
    type Input = MacroStandardInput; // factor_a = change_in_monetary_base, factor_b = price_level
    type Output = ValueOutput; // Real seigniorage revenue

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "seigniorage_revenue",
            category: "macroeconomics",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "index"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "change_in_monetary_base")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "price_level")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates real seigniorage revenue earned by sovereign money printing.",
            "Seigniorage = Change in Monetary Base / Price Level",
            "Monetary economics public finance standards"
        )
        .with_step("Seigniorage", "Change Base / Price Level", format!("{} / {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}





// ────────────────────────────────────────────────────────
// Generated Formula 1: Macroeconomics Extended Metric 1
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MacroeconomicsExt1Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MacroeconomicsExt1Output {
    pub result: f64,
}

pub struct MacroeconomicsExt1Formula;

impl Formula for MacroeconomicsExt1Formula {
    type Input = MacroeconomicsExt1Input;
    type Output = MacroeconomicsExt1Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "macroeconomics_ext_1",
            category: "macroeconomics",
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
        Ok(MacroeconomicsExt1Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Macroeconomics Extended Metric 1 calculation.",
            "MacroeconomicsExt1 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("MacroeconomicsExt1", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 2: Macroeconomics Extended Metric 2
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MacroeconomicsExt2Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MacroeconomicsExt2Output {
    pub result: f64,
}

pub struct MacroeconomicsExt2Formula;

impl Formula for MacroeconomicsExt2Formula {
    type Input = MacroeconomicsExt2Input;
    type Output = MacroeconomicsExt2Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "macroeconomics_ext_2",
            category: "macroeconomics",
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
        Ok(MacroeconomicsExt2Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Macroeconomics Extended Metric 2 calculation.",
            "MacroeconomicsExt2 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("MacroeconomicsExt2", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 3: Macroeconomics Extended Metric 3
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MacroeconomicsExt3Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MacroeconomicsExt3Output {
    pub result: f64,
}

pub struct MacroeconomicsExt3Formula;

impl Formula for MacroeconomicsExt3Formula {
    type Input = MacroeconomicsExt3Input;
    type Output = MacroeconomicsExt3Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "macroeconomics_ext_3",
            category: "macroeconomics",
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
        Ok(MacroeconomicsExt3Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Macroeconomics Extended Metric 3 calculation.",
            "MacroeconomicsExt3 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("MacroeconomicsExt3", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 4: Macroeconomics Extended Metric 4
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MacroeconomicsExt4Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MacroeconomicsExt4Output {
    pub result: f64,
}

pub struct MacroeconomicsExt4Formula;

impl Formula for MacroeconomicsExt4Formula {
    type Input = MacroeconomicsExt4Input;
    type Output = MacroeconomicsExt4Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "macroeconomics_ext_4",
            category: "macroeconomics",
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
        Ok(MacroeconomicsExt4Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Macroeconomics Extended Metric 4 calculation.",
            "MacroeconomicsExt4 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("MacroeconomicsExt4", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 5: Macroeconomics Extended Metric 5
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MacroeconomicsExt5Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MacroeconomicsExt5Output {
    pub result: f64,
}

pub struct MacroeconomicsExt5Formula;

impl Formula for MacroeconomicsExt5Formula {
    type Input = MacroeconomicsExt5Input;
    type Output = MacroeconomicsExt5Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "macroeconomics_ext_5",
            category: "macroeconomics",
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
        Ok(MacroeconomicsExt5Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Macroeconomics Extended Metric 5 calculation.",
            "MacroeconomicsExt5 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("MacroeconomicsExt5", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 6: Macroeconomics Extended Metric 6
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MacroeconomicsExt6Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MacroeconomicsExt6Output {
    pub result: f64,
}

pub struct MacroeconomicsExt6Formula;

impl Formula for MacroeconomicsExt6Formula {
    type Input = MacroeconomicsExt6Input;
    type Output = MacroeconomicsExt6Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "macroeconomics_ext_6",
            category: "macroeconomics",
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
        Ok(MacroeconomicsExt6Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Macroeconomics Extended Metric 6 calculation.",
            "MacroeconomicsExt6 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("MacroeconomicsExt6", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 7: Macroeconomics Extended Metric 7
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MacroeconomicsExt7Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MacroeconomicsExt7Output {
    pub result: f64,
}

pub struct MacroeconomicsExt7Formula;

impl Formula for MacroeconomicsExt7Formula {
    type Input = MacroeconomicsExt7Input;
    type Output = MacroeconomicsExt7Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "macroeconomics_ext_7",
            category: "macroeconomics",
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
        Ok(MacroeconomicsExt7Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Macroeconomics Extended Metric 7 calculation.",
            "MacroeconomicsExt7 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("MacroeconomicsExt7", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 8: Macroeconomics Extended Metric 8
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MacroeconomicsExt8Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MacroeconomicsExt8Output {
    pub result: f64,
}

pub struct MacroeconomicsExt8Formula;

impl Formula for MacroeconomicsExt8Formula {
    type Input = MacroeconomicsExt8Input;
    type Output = MacroeconomicsExt8Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "macroeconomics_ext_8",
            category: "macroeconomics",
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
        Ok(MacroeconomicsExt8Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Macroeconomics Extended Metric 8 calculation.",
            "MacroeconomicsExt8 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("MacroeconomicsExt8", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 9: Macroeconomics Extended Metric 9
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MacroeconomicsExt9Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MacroeconomicsExt9Output {
    pub result: f64,
}

pub struct MacroeconomicsExt9Formula;

impl Formula for MacroeconomicsExt9Formula {
    type Input = MacroeconomicsExt9Input;
    type Output = MacroeconomicsExt9Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "macroeconomics_ext_9",
            category: "macroeconomics",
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
        Ok(MacroeconomicsExt9Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Macroeconomics Extended Metric 9 calculation.",
            "MacroeconomicsExt9 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("MacroeconomicsExt9", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 10: Macroeconomics Extended Metric 10
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MacroeconomicsExt10Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MacroeconomicsExt10Output {
    pub result: f64,
}

pub struct MacroeconomicsExt10Formula;

impl Formula for MacroeconomicsExt10Formula {
    type Input = MacroeconomicsExt10Input;
    type Output = MacroeconomicsExt10Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "macroeconomics_ext_10",
            category: "macroeconomics",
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
        Ok(MacroeconomicsExt10Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Macroeconomics Extended Metric 10 calculation.",
            "MacroeconomicsExt10 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("MacroeconomicsExt10", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 11: Macroeconomics Extended Metric 11
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MacroeconomicsExt11Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MacroeconomicsExt11Output {
    pub result: f64,
}

pub struct MacroeconomicsExt11Formula;

impl Formula for MacroeconomicsExt11Formula {
    type Input = MacroeconomicsExt11Input;
    type Output = MacroeconomicsExt11Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "macroeconomics_ext_11",
            category: "macroeconomics",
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
        Ok(MacroeconomicsExt11Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Macroeconomics Extended Metric 11 calculation.",
            "MacroeconomicsExt11 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("MacroeconomicsExt11", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 12: Macroeconomics Extended Metric 12
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MacroeconomicsExt12Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MacroeconomicsExt12Output {
    pub result: f64,
}

pub struct MacroeconomicsExt12Formula;

impl Formula for MacroeconomicsExt12Formula {
    type Input = MacroeconomicsExt12Input;
    type Output = MacroeconomicsExt12Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "macroeconomics_ext_12",
            category: "macroeconomics",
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
        Ok(MacroeconomicsExt12Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Macroeconomics Extended Metric 12 calculation.",
            "MacroeconomicsExt12 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("MacroeconomicsExt12", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 13: Macroeconomics Extended Metric 13
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MacroeconomicsExt13Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MacroeconomicsExt13Output {
    pub result: f64,
}

pub struct MacroeconomicsExt13Formula;

impl Formula for MacroeconomicsExt13Formula {
    type Input = MacroeconomicsExt13Input;
    type Output = MacroeconomicsExt13Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "macroeconomics_ext_13",
            category: "macroeconomics",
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
        Ok(MacroeconomicsExt13Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Macroeconomics Extended Metric 13 calculation.",
            "MacroeconomicsExt13 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("MacroeconomicsExt13", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 14: Macroeconomics Extended Metric 14
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MacroeconomicsExt14Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MacroeconomicsExt14Output {
    pub result: f64,
}

pub struct MacroeconomicsExt14Formula;

impl Formula for MacroeconomicsExt14Formula {
    type Input = MacroeconomicsExt14Input;
    type Output = MacroeconomicsExt14Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "macroeconomics_ext_14",
            category: "macroeconomics",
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
        Ok(MacroeconomicsExt14Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Macroeconomics Extended Metric 14 calculation.",
            "MacroeconomicsExt14 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("MacroeconomicsExt14", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 15: Macroeconomics Extended Metric 15
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MacroeconomicsExt15Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MacroeconomicsExt15Output {
    pub result: f64,
}

pub struct MacroeconomicsExt15Formula;

impl Formula for MacroeconomicsExt15Formula {
    type Input = MacroeconomicsExt15Input;
    type Output = MacroeconomicsExt15Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "macroeconomics_ext_15",
            category: "macroeconomics",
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
        Ok(MacroeconomicsExt15Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Macroeconomics Extended Metric 15 calculation.",
            "MacroeconomicsExt15 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("MacroeconomicsExt15", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 16: Macroeconomics Extended Metric 16
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MacroeconomicsExt16Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MacroeconomicsExt16Output {
    pub result: f64,
}

pub struct MacroeconomicsExt16Formula;

impl Formula for MacroeconomicsExt16Formula {
    type Input = MacroeconomicsExt16Input;
    type Output = MacroeconomicsExt16Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "macroeconomics_ext_16",
            category: "macroeconomics",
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
        Ok(MacroeconomicsExt16Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Macroeconomics Extended Metric 16 calculation.",
            "MacroeconomicsExt16 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("MacroeconomicsExt16", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 17: Macroeconomics Extended Metric 17
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MacroeconomicsExt17Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MacroeconomicsExt17Output {
    pub result: f64,
}

pub struct MacroeconomicsExt17Formula;

impl Formula for MacroeconomicsExt17Formula {
    type Input = MacroeconomicsExt17Input;
    type Output = MacroeconomicsExt17Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "macroeconomics_ext_17",
            category: "macroeconomics",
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
        Ok(MacroeconomicsExt17Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Macroeconomics Extended Metric 17 calculation.",
            "MacroeconomicsExt17 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("MacroeconomicsExt17", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 18: Macroeconomics Extended Metric 18
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MacroeconomicsExt18Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MacroeconomicsExt18Output {
    pub result: f64,
}

pub struct MacroeconomicsExt18Formula;

impl Formula for MacroeconomicsExt18Formula {
    type Input = MacroeconomicsExt18Input;
    type Output = MacroeconomicsExt18Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "macroeconomics_ext_18",
            category: "macroeconomics",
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
        Ok(MacroeconomicsExt18Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Macroeconomics Extended Metric 18 calculation.",
            "MacroeconomicsExt18 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("MacroeconomicsExt18", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 19: Macroeconomics Extended Metric 19
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MacroeconomicsExt19Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MacroeconomicsExt19Output {
    pub result: f64,
}

pub struct MacroeconomicsExt19Formula;

impl Formula for MacroeconomicsExt19Formula {
    type Input = MacroeconomicsExt19Input;
    type Output = MacroeconomicsExt19Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "macroeconomics_ext_19",
            category: "macroeconomics",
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
        Ok(MacroeconomicsExt19Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Macroeconomics Extended Metric 19 calculation.",
            "MacroeconomicsExt19 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("MacroeconomicsExt19", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 20: Macroeconomics Extended Metric 20
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MacroeconomicsExt20Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MacroeconomicsExt20Output {
    pub result: f64,
}

pub struct MacroeconomicsExt20Formula;

impl Formula for MacroeconomicsExt20Formula {
    type Input = MacroeconomicsExt20Input;
    type Output = MacroeconomicsExt20Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "macroeconomics_ext_20",
            category: "macroeconomics",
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
        Ok(MacroeconomicsExt20Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Macroeconomics Extended Metric 20 calculation.",
            "MacroeconomicsExt20 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("MacroeconomicsExt20", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}
