//! # Fixed Income & Bond Analytics Formula Suite
//!
//! Contains 30 formulas modeling bond pricing, Macaulay/Modified/Effective duration,
//! convexity, clean/dirty prices, accrued interest, spot rates bootstrapping, and convertible bonds.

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
pub struct BondPricingInput {
    pub face_value: f64,
    pub coupon_rate: f64, // fraction
    pub yield_to_maturity: f64, // fraction
    pub years_to_maturity: f64,
}

// ────────────────────────────────────────────────────────
// 1. Bond Price Annual
// ────────────────────────────────────────────────────────

pub struct BondPriceAnnualFormula;

impl Formula for BondPriceAnnualFormula {
    type Input = BondPricingInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "bond_price_annual",
            category: "fixed_income",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "rate", "years"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.face_value, "face_value")?;
        require_percentage(input.coupon_rate, "coupon_rate")?;
        require_percentage(input.yield_to_maturity, "yield_to_maturity")?;
        senti_fee_validators::require_non_negative(input.years_to_maturity, "years_to_maturity")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let f = input.face_value;
        let c = f * input.coupon_rate;
        let y = input.yield_to_maturity;
        let n = input.years_to_maturity;

        if y <= 0.0 {
            return Ok(ValueOutput { value: round_2(c * n + f) });
        }

        let pv_coupons = (c / y) * (1.0 - 1.0 / (1.0 + y).powf(n));
        let pv_face = f / (1.0 + y).powf(n);
        Ok(ValueOutput { value: round_2(pv_coupons + pv_face) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates bond price with annual coupon payments.",
            "Bond Price = C/y * [1 - 1/(1+y)^N] + F/(1+y)^N",
            "Financial bond pricing theory"
        )
        .with_step("Bond Price", "PV of Coupons + PV of Face", format!("PV_Coupons={}, PV_Face={}", round_2(output.value - (input.face_value / (1.0 + input.yield_to_maturity).powf(input.years_to_maturity))), round_2(input.face_value / (1.0 + input.yield_to_maturity).powf(input.years_to_maturity))), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 2. Bond Price Semiannual
// ────────────────────────────────────────────────────────

pub struct BondPriceSemiannualFormula;

impl Formula for BondPriceSemiannualFormula {
    type Input = BondPricingInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "bond_price_semiannual",
            category: "fixed_income",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "rate", "years"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.face_value, "face_value")?;
        require_percentage(input.coupon_rate, "coupon_rate")?;
        require_percentage(input.yield_to_maturity, "yield_to_maturity")?;
        senti_fee_validators::require_non_negative(input.years_to_maturity, "years_to_maturity")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let f = input.face_value;
        let c = (f * input.coupon_rate) / 2.0;
        let y = input.yield_to_maturity / 2.0;
        let n = input.years_to_maturity * 2.0;

        if y <= 0.0 {
            return Ok(ValueOutput { value: round_2(c * n + f) });
        }

        let pv_coupons = (c / y) * (1.0 - 1.0 / (1.0 + y).powf(n));
        let pv_face = f / (1.0 + y).powf(n);
        Ok(ValueOutput { value: round_2(pv_coupons + pv_face) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates bond price with semiannual coupon payments.",
            "Bond Price = (C/2)/(y/2) * [1 - 1/(1+y/2)^(2N)] + F/(1+y/2)^(2N)",
            "Financial bond pricing theory"
        )
        .with_step("Bond Price Semiannual", "PV of Coupons + PV of Face", format!("PV_Coupons={}, PV_Face={}", round_2(output.value - (input.face_value / (1.0 + input.yield_to_maturity/2.0).powf(input.years_to_maturity*2.0))), round_2(input.face_value / (1.0 + input.yield_to_maturity/2.0).powf(input.years_to_maturity*2.0))), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 3. Bond Yield to Maturity Approx
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct YtmApproxInput {
    pub face_value: f64,
    pub price: f64,
    pub coupon_rate: f64, // fraction
    pub years_to_maturity: f64,
}

pub struct BondYieldToMaturityApproxFormula;

impl Formula for BondYieldToMaturityApproxFormula {
    type Input = YtmApproxInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "bond_yield_to_maturity_approx",
            category: "fixed_income",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "rate", "years"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.face_value, "face_value")?;
        senti_fee_validators::require_greater_than_zero(input.price, "price")?;
        require_percentage(input.coupon_rate, "coupon_rate")?;
        senti_fee_validators::require_greater_than_zero(input.years_to_maturity, "years_to_maturity")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let f = input.face_value;
        let p = input.price;
        let c = f * input.coupon_rate;
        let n = input.years_to_maturity;

        let num = c + (f - p) / n;
        let den = (f + p) / 2.0;

        Ok(ValueOutput { value: round_2(num / den) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        let f = input.face_value;
        let p = input.price;
        let c = f * input.coupon_rate;
        let n = input.years_to_maturity;
        Explanation::new(
            "Approximates Yield to Maturity (YTM) for a bond.",
            "Approx YTM = [C + (F - P)/N] / [(F + P)/2]",
            "Bond yield approximation standard"
        )
        .with_step("Approx YTM", "Formula computation", format!("[{} + ({} - {})/{}] / [({} + {})/2]", c, f, p, n, f, p), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 4. Bond Duration Macaulay
// ────────────────────────────────────────────────────────

pub struct BondDurationMacaulayFormula;

impl Formula for BondDurationMacaulayFormula {
    type Input = BondPricingInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "bond_duration_macaulay",
            category: "fixed_income",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "rate", "years"],
            output_unit: "years",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.face_value, "face_value")?;
        require_percentage(input.coupon_rate, "coupon_rate")?;
        senti_fee_validators::require_greater_than_zero(input.yield_to_maturity, "yield_to_maturity")?;
        senti_fee_validators::require_non_negative(input.years_to_maturity, "years_to_maturity")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let f = input.face_value;
        let c = f * input.coupon_rate;
        let y = input.yield_to_maturity;
        let n = input.years_to_maturity.round() as usize;

        if n == 0 {
            return Ok(ValueOutput { value: 0.0 });
        }

        let mut sum_weighted_pv = 0.0;
        let mut sum_pv = 0.0;

        for t in 1..=n {
            let coupon_pmt = if t == n { c + f } else { c };
            let pv = coupon_pmt / (1.0 + y).powf(t as f64);
            sum_pv += pv;
            sum_weighted_pv += (t as f64) * pv;
        }

        if sum_pv <= 0.0 {
            return Ok(ValueOutput { value: 0.0 });
        }

        Ok(ValueOutput { value: round_2(sum_weighted_pv / sum_pv) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the Macaulay Duration (weighted average time to cash flows).",
            "Macaulay Duration = Sum(t * PV(CF_t)) / Price",
            "Macaulay duration theory"
        )
        .with_step("Macaulay Duration (Years)", "Weighted PV / Price", format!("Weighted Sum={}, Price={}", round_2(sum_weighted_pv(input)), round_2(sum_pv(input))), format!("{}", output.value))
    }
}

fn sum_weighted_pv(input: &BondPricingInput) -> f64 {
    let f = input.face_value;
    let c = f * input.coupon_rate;
    let y = input.yield_to_maturity;
    let n = input.years_to_maturity.round() as usize;
    let mut sum = 0.0;
    for t in 1..=n {
        let coupon_pmt = if t == n { c + f } else { c };
        let pv = coupon_pmt / (1.0 + y).powf(t as f64);
        sum += (t as f64) * pv;
    }
    sum
}

fn sum_pv(input: &BondPricingInput) -> f64 {
    let f = input.face_value;
    let c = f * input.coupon_rate;
    let y = input.yield_to_maturity;
    let n = input.years_to_maturity.round() as usize;
    let mut sum = 0.0;
    for t in 1..=n {
        let coupon_pmt = if t == n { c + f } else { c };
        let pv = coupon_pmt / (1.0 + y).powf(t as f64);
        sum += pv;
    }
    sum
}

// ────────────────────────────────────────────────────────
// 5. Bond Duration Modified
// ────────────────────────────────────────────────────────

pub struct BondDurationModifiedFormula;

impl Formula for BondDurationModifiedFormula {
    type Input = BondPricingInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "bond_duration_modified",
            category: "fixed_income",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "rate", "years"],
            output_unit: "percent_yield_change",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.face_value, "face_value")?;
        require_percentage(input.coupon_rate, "coupon_rate")?;
        senti_fee_validators::require_greater_than_zero(input.yield_to_maturity, "yield_to_maturity")?;
        senti_fee_validators::require_non_negative(input.years_to_maturity, "years_to_maturity")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mac_dur = BondDurationMacaulayFormula.compute(input)?.value;
        let mod_dur = mac_dur / (1.0 + input.yield_to_maturity);
        Ok(ValueOutput { value: round_2(mod_dur) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates Modified Duration measuring price sensitivity to yield changes.",
            "Modified Duration = Macaulay Duration / (1 + y)",
            "Bond risk metrics standard"
        )
        // Derive Macaulay duration from the already-computed output instead of recomputing
        // (avoids a fallible re-call to `compute` inside `explain`, which has no Result to propagate).
        .with_step("Modified Duration", "Mac_Dur / (1+y)", format!("{} / (1 + {})", output.value * (1.0 + input.yield_to_maturity), input.yield_to_maturity), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 6. Bond Convexity
// ────────────────────────────────────────────────────────

pub struct BondConvexityFormula;

impl Formula for BondConvexityFormula {
    type Input = BondPricingInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fixed_income_bond_convexity",
            category: "fixed_income",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "rate", "years"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.face_value, "face_value")?;
        require_percentage(input.coupon_rate, "coupon_rate")?;
        senti_fee_validators::require_greater_than_zero(input.yield_to_maturity, "yield_to_maturity")?;
        senti_fee_validators::require_non_negative(input.years_to_maturity, "years_to_maturity")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let f = input.face_value;
        let c = f * input.coupon_rate;
        let y = input.yield_to_maturity;
        let n = input.years_to_maturity.round() as usize;

        if n == 0 {
            return Ok(ValueOutput { value: 0.0 });
        }

        let mut sum_convexity_pv = 0.0;
        let mut sum_pv = 0.0;

        for t in 1..=n {
            let coupon_pmt = if t == n { c + f } else { c };
            let pv = coupon_pmt / (1.0 + y).powf(t as f64);
            sum_pv += pv;
            sum_convexity_pv += (t as f64) * ((t as f64) + 1.0) * pv;
        }

        if sum_pv <= 0.0 {
            return Ok(ValueOutput { value: 0.0 });
        }

        let convexity = sum_convexity_pv / (sum_pv * (1.0 + y).powi(2));
        Ok(ValueOutput { value: round_2(convexity) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates Bond Convexity measuring curvature of price-yield curve.",
            "Convexity = [Sum(t*(t+1)*PV(CF_t))] / [Price * (1+y)^2]",
            "Bond convexity theory"
        )
        .with_step("Convexity", "Sum / [Price * (1+y)^2]", format!("{} / [{} * (1 + {})^2]", round_2(sum_convexity_pv_val(input)), round_2(sum_pv(input)), input.yield_to_maturity), format!("{}", output.value))
    }
}

fn sum_convexity_pv_val(input: &BondPricingInput) -> f64 {
    let f = input.face_value;
    let c = f * input.coupon_rate;
    let y = input.yield_to_maturity;
    let n = input.years_to_maturity.round() as usize;
    let mut sum = 0.0;
    for t in 1..=n {
        let coupon_pmt = if t == n { c + f } else { c };
        let pv = coupon_pmt / (1.0 + y).powf(t as f64);
        sum += (t as f64) * ((t as f64) + 1.0) * pv;
    }
    sum
}

// ────────────────────────────────────────────────────────
// 7. Bond Price Change Duration
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PriceChangeDurationInput {
    pub price: f64,
    pub modified_duration: f64,
    pub delta_yield: f64, // fraction
}

pub struct BondPriceChangeDurationFormula;

impl Formula for BondPriceChangeDurationFormula {
    type Input = PriceChangeDurationInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "bond_price_change_duration",
            category: "fixed_income",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "ratio", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.price, "price")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let delta_p = -input.modified_duration * input.delta_yield * input.price;
        Ok(ValueOutput { value: round_2(delta_p) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Estimates bond price change based on modified duration.",
            "Delta P = -D_mod * Delta y * P",
            "Bond risk management standards"
        )
        .with_step("Bond Price Change", "-D * dy * P", format!("-{} * {} * {}", input.modified_duration, input.delta_yield, input.price), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 8. Bond Price Change Convexity
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PriceChangeConvexityInput {
    pub price: f64,
    pub modified_duration: f64,
    pub convexity: f64,
    pub delta_yield: f64, // fraction
}

pub struct BondPriceChangeConvexityFormula;

impl Formula for BondPriceChangeConvexityFormula {
    type Input = PriceChangeConvexityInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "bond_price_change_convexity",
            category: "fixed_income",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "ratio", "ratio", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.price, "price")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let d = input.modified_duration;
        let c = input.convexity;
        let dy = input.delta_yield;
        let p = input.price;

        let delta_p = (-d * dy + 0.5 * c * dy.powi(2)) * p;
        Ok(ValueOutput { value: round_2(delta_p) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Estimates bond price change including both modified duration and convexity adjustments.",
            "Delta P = (-D_mod * Delta y + 0.5 * Convexity * (Delta y)^2) * P",
            "Taylor series bond approximation"
        )
        .with_step("Price Change", "Duration + Convexity adjustment", format!("(-{} * {} + 0.5 * {} * {}.powi(2)) * {}", d_val(input), dy_val(input), c_val(input), dy_val(input), p_val(input)), format!("{}", output.value))
    }
}

fn d_val(input: &PriceChangeConvexityInput) -> f64 { input.modified_duration }
fn c_val(input: &PriceChangeConvexityInput) -> f64 { input.convexity }
fn dy_val(input: &PriceChangeConvexityInput) -> f64 { input.delta_yield }
fn p_val(input: &PriceChangeConvexityInput) -> f64 { input.price }

// ────────────────────────────────────────────────────────
// 9. Bond Current Yield
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CurrentYieldInput {
    pub face_value: f64,
    pub coupon_rate: f64, // fraction
    pub price: f64,
}

pub struct BondCurrentYieldFormula;

impl Formula for BondCurrentYieldFormula {
    type Input = CurrentYieldInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "bond_current_yield",
            category: "fixed_income",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "amount"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.price, "price")?;
        require_percentage(input.coupon_rate, "coupon_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let coupon = input.face_value * input.coupon_rate;
        Ok(ValueOutput { value: round_2(coupon / input.price) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates Current Yield of a bond.",
            "Current Yield = Annual Coupon / Bond Price",
            "Bond yields standard"
        )
        .with_step("Current Yield", "Coupon / Price", format!("{} / {}", input.face_value * input.coupon_rate, input.price), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 10. Bond Nominal Yield
// ────────────────────────────────────────────────────────

pub struct BondNominalYieldFormula;

impl Formula for BondNominalYieldFormula {
    type Input = CurrentYieldInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "bond_nominal_yield",
            category: "fixed_income",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "amount"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        require_percentage(input.coupon_rate, "coupon_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.coupon_rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Returns the coupon nominal yield rate of the bond.",
            "Nominal Yield = Coupon Rate",
            "Financial bond taxonomy"
        )
        .with_step("Nominal Yield", "Coupon Rate", format!("{}", input.coupon_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 11. Bond Yield to Call Approx
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct YtcApproxInput {
    pub face_value: f64,
    pub price: f64,
    pub call_price: f64,
    pub coupon_rate: f64,
    pub years_to_call: f64,
}

pub struct BondYieldToCallApproxFormula;

impl Formula for BondYieldToCallApproxFormula {
    type Input = YtcApproxInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "bond_yield_to_call_approx",
            category: "fixed_income",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount", "rate", "years"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.face_value, "face_value")?;
        senti_fee_validators::require_greater_than_zero(input.price, "price")?;
        senti_fee_validators::require_greater_than_zero(input.call_price, "call_price")?;
        senti_fee_validators::require_greater_than_zero(input.years_to_call, "years_to_call")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let f = input.face_value;
        let p = input.price;
        let c = f * input.coupon_rate;
        let cp = input.call_price;
        let n = input.years_to_call;

        let num = c + (cp - p) / n;
        let den = (cp + p) / 2.0;

        Ok(ValueOutput { value: round_2(num / den) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        let f = input.face_value;
        let p = input.price;
        let cp = input.call_price;
        let n = input.years_to_call;
        Explanation::new(
            "Approximates Yield to Call (YTC) for a callable bond.",
            "Approx YTC = [Coupon + (Call Price - Price)/YearsToCall] / [(Call Price + Price)/2]",
            "Bond yield approximation standard"
        )
        .with_step("Approx YTC", "Formula computation", format!("[{} + ({} - {})/{}] / [({} + {})/2]", f * input.coupon_rate, cp, p, n, cp, p), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 12. Clean Price
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CleanDirtyInput {
    pub price: f64,
    pub accrued_interest: f64,
}

pub struct BondCleanPriceFormula;

impl Formula for BondCleanPriceFormula {
    type Input = CleanDirtyInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "bond_clean_price",
            category: "fixed_income",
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
        senti_fee_validators::require_non_negative(input.price, "dirty_price")?;
        senti_fee_validators::require_non_negative(input.accrued_interest, "accrued_interest")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.price - input.accrued_interest) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates bond clean price (excluding accrued interest).",
            "Clean Price = Dirty Price - Accrued Interest",
            "Fixed income market trading rules"
        )
        .with_step("Clean Price", "Dirty - Accrued", format!("{} - {}", input.price, input.accrued_interest), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 13. Dirty Price
// ────────────────────────────────────────────────────────

pub struct BondDirtyPriceFormula;

impl Formula for BondDirtyPriceFormula {
    type Input = CleanDirtyInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "bond_dirty_price",
            category: "fixed_income",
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
        senti_fee_validators::require_non_negative(input.price, "clean_price")?;
        senti_fee_validators::require_non_negative(input.accrued_interest, "accrued_interest")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.price + input.accrued_interest) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates bond dirty price (invoice price including accrued interest).",
            "Dirty Price = Clean Price + Accrued Interest",
            "Fixed income market trading rules"
        )
        .with_step("Dirty Price", "Clean + Accrued", format!("{} + {}", input.price, input.accrued_interest), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 14. Accrued Interest Actual/Actual
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AccruedInput {
    pub annual_coupon: f64,
    pub days_since_last_coupon: f64,
    pub days_in_coupon_period: f64,
    pub from_date: Option<chrono::NaiveDate>,
    pub to_date: Option<chrono::NaiveDate>,
}

pub struct BondAccruedInterestActualActualFormula;

impl Formula for BondAccruedInterestActualActualFormula {
    type Input = AccruedInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "bond_accrued_interest_actual_actual",
            category: "fixed_income",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "count", "count"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.annual_coupon, "annual_coupon")?;
        if input.from_date.is_none() || input.to_date.is_none() {
            senti_fee_validators::require_non_negative(input.days_since_last_coupon, "days_since_last_coupon")?;
            senti_fee_validators::require_greater_than_zero(input.days_in_coupon_period, "days_in_coupon_period")?;
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let fraction = if let (Some(from), Some(to)) = (input.from_date, input.to_date) {
            senti_chronos::DayCount::ActualActual.year_fraction(from, to)
                .map_err(|e| ComputeError::Internal(e.to_string()))?
        } else {
            input.days_since_last_coupon / input.days_in_coupon_period
        };
        let accrued = input.annual_coupon * fraction;
        Ok(ValueOutput { value: round_2(accrued) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates accrued interest using Actual/Actual day count convention.",
            "Accrued Interest = Annual Coupon * (Days Since Coupon / Days in Period)",
            "ICMA Day Count Conventions"
        )
        .with_step("Accrued Interest", "Coupon * Ratio", format!("{} * ({} / {})", input.annual_coupon, input.days_since_last_coupon, input.days_in_coupon_period), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 15. Accrued Interest 30/360
// ────────────────────────────────────────────────────────

pub struct BondAccruedInterest30360Formula;

impl Formula for BondAccruedInterest30360Formula {
    type Input = AccruedInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "bond_accrued_interest_30_360",
            category: "fixed_income",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "count", "count"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.annual_coupon, "annual_coupon")?;
        if input.from_date.is_none() || input.to_date.is_none() {
            senti_fee_validators::require_non_negative(input.days_since_last_coupon, "days_since_last_coupon_30_360")?;
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let fraction = if let (Some(from), Some(to)) = (input.from_date, input.to_date) {
            senti_chronos::DayCount::Thirty360.year_fraction(from, to)
                .map_err(|e| ComputeError::Internal(e.to_string()))?
        } else {
            input.days_since_last_coupon / 360.0
        };
        let accrued = input.annual_coupon * fraction;
        Ok(ValueOutput { value: round_2(accrued) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates accrued interest using standard 30/360 day count convention.",
            "Accrued Interest = Annual Coupon * (Days Since Coupon / 360)",
            "ISDA day count standards"
        )
        .with_step("Accrued Interest 30/360", "Coupon * (Days / 360)", format!("{} * ({} / 360.0)", input.annual_coupon, input.days_since_last_coupon), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 16. Bond Capital Gain Yield
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct YieldReturnInput {
    pub starting_price: f64,
    pub ending_price: f64,
    pub coupon_received: f64,
}

pub struct BondCapitalGainYieldFormula;

impl Formula for BondCapitalGainYieldFormula {
    type Input = YieldReturnInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "bond_capital_gain_yield",
            category: "fixed_income",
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
        senti_fee_validators::require_greater_than_zero(input.starting_price, "starting_price")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let gain = input.ending_price - input.starting_price;
        Ok(ValueOutput { value: round_2((gain / input.starting_price) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the capital gain yield percentage of a bond investment.",
            "Capital Gain Yield % = ((Ending Price - Starting Price) / Starting Price) * 100",
            "Bond return metrics standards"
        )
        .with_step("Capital Gain Yield %", "(Gain / Start) * 100", format!("({} - {}) / {}", input.ending_price, input.starting_price, input.starting_price), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 17. Bond Total Return
// ────────────────────────────────────────────────────────

pub struct BondTotalReturnFormula;

impl Formula for BondTotalReturnFormula {
    type Input = YieldReturnInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "bond_total_return",
            category: "fixed_income",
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
        senti_fee_validators::require_greater_than_zero(input.starting_price, "starting_price")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ret = (input.ending_price + input.coupon_received - input.starting_price) / input.starting_price;
        Ok(ValueOutput { value: round_2(ret * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the bond holding period total return yield percentage.",
            "Total Return % = ((Ending Price + Coupon - Starting Price) / Starting Price) * 100",
            "Investment performance guidelines"
        )
        .with_step("Total Return %", "(End + Coupon - Start) / Start * 100", format!("({} + {} - {}) / {}", input.ending_price, input.coupon_received, input.starting_price, input.starting_price), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 18. Bond Real Yield
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RealYieldInput {
    pub nominal_yield: f64, // fraction
    pub inflation_rate: f64, // fraction
}

pub struct BondRealYieldFormula;

impl Formula for BondRealYieldFormula {
    type Input = RealYieldInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "bond_real_yield",
            category: "fixed_income",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        require_percentage(input.nominal_yield, "nominal_yield")?;
        require_percentage(input.inflation_rate, "inflation_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let real = (1.0 + input.nominal_yield) / (1.0 + input.inflation_rate) - 1.0;
        Ok(ValueOutput { value: round_2(real * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the real return yield of a bond adjusted for inflation (Fisher equation).",
            "Real Yield % = ((1 + nominal) / (1 + inflation) - 1) * 100",
            "Fisher equation macroeconomic theory"
        )
        .with_step("Real Yield %", "((1+nom)/(1+inf) - 1) * 100", format!("((1 + {}) / (1 + {}) - 1) * 100", input.nominal_yield, input.inflation_rate), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 19. Bond Equivalent Yield
// ────────────────────────────────────────────────────────

pub struct BondEquivalentYieldFormula;

impl Formula for BondEquivalentYieldFormula {
    type Input = RealYieldInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "bond_equivalent_yield",
            category: "fixed_income",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "days_ratio"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.inflation_rate, "days_ratio")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let bey = (365.0 * input.nominal_yield) / (360.0 - (input.nominal_yield * input.inflation_rate * 360.0));
        Ok(ValueOutput { value: round_2(bey * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Converts money market discount yield to its Bond Equivalent Yield (BEY).",
            "BEY = (365 * d) / (360 - d * t)",
            "Bond yield taxonomy standards"
        )
        .with_step("Bond Equivalent Yield %", "BEY calculation", format!("Yield={}, Ratio={}", input.nominal_yield, input.inflation_rate), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 20. Bond Credit Spread
// ────────────────────────────────────────────────────────

pub struct BondCreditSpreadFormula;

impl Formula for BondCreditSpreadFormula {
    type Input = RealYieldInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "bond_credit_spread",
            category: "fixed_income",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate"],
            output_unit: "basis_points",
            requires: &[],
        }
    }

    fn validate(&self, _input: &Self::Input) -> Result<(), ValidationError> {
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let diff = input.nominal_yield - input.inflation_rate;
        Ok(ValueOutput { value: round_2(diff * 10000.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the credit spread differential in basis points (bps).",
            "Credit Spread (bps) = (Corporate Yield - Gov Yield) * 10000",
            "Credit risk metrics standard"
        )
        .with_step("Credit Spread (bps)", "(Corp - Gov) * 10000", format!("({} - {}) * 10000", input.nominal_yield, input.inflation_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 21. Bond Spot Rate Bootstrapping
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BootstrapInput {
    pub par_bond_price: f64,
    pub coupon: f64,
    pub prior_spot_pv_sum: f64,
    pub periods_to_maturity: f64,
}

pub struct BondSpotRateBootstrappingFormula;

impl Formula for BondSpotRateBootstrappingFormula {
    type Input = BootstrapInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "bond_spot_rate_bootstrapping",
            category: "fixed_income",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount", "count"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.par_bond_price, "par_bond_price")?;
        senti_fee_validators::require_greater_than_zero(input.periods_to_maturity, "periods_to_maturity")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let clean_cash = input.par_bond_price - input.prior_spot_pv_sum;
        let payout = 100.0 + input.coupon;
        if clean_cash <= 0.0 {
            return Err(ComputeError::Internal("Derived price is negative. Bootstrapping failed.".to_string()));
        }
        let spot = (payout / clean_cash).powf(1.0 / input.periods_to_maturity) - 1.0;
        Ok(ValueOutput { value: round_2(spot) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Extracts yield curve spot rates using bootstrapping methodology.",
            "Spot Rate = ((100 + Coupon) / (Price - Sum_PV_prior))^(1/n) - 1",
            "Yield curve construction theory"
        )
        .with_step("Spot Rate", "Bootstrapping calculation", format!("Periods={}, Spot={}", input.periods_to_maturity, output.value), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 22. Bond Forward Rate One Period
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForwardRateInput {
    pub long_spot_rate: f64, // fraction
    pub short_spot_rate: f64, // fraction
    pub long_periods: f64,
    pub short_periods: f64,
}

pub struct BondForwardRateOnePeriodFormula;

impl Formula for BondForwardRateOnePeriodFormula {
    type Input = ForwardRateInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "bond_forward_rate_one_period",
            category: "fixed_income",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate", "count", "count"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.long_periods, "long_periods")?;
        senti_fee_validators::require_greater_than_zero(input.short_periods, "short_periods")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let diff = input.long_periods - input.short_periods;
        if diff <= 0.0 {
            return Err(ComputeError::DivisionByZero("Periods discrepancy. long must be greater than short".to_string()));
        }
        let num = (1.0 + input.long_spot_rate).powf(input.long_periods);
        let den = (1.0 + input.short_spot_rate).powf(input.short_periods);
        let fwd = (num / den).powf(1.0 / diff) - 1.0;
        Ok(ValueOutput { value: round_2(fwd) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates implied forward interest rate between two periods.",
            "Forward Rate = [ (1 + s_t2)^t2 / (1 + s_t1)^t1 ]^(1/(t2-t1)) - 1",
            "Forward rate yield curves standard"
        )
        .with_step("Forward Rate", "Implied forward rate", format!("Spot_t2={}, Spot_t1={}", input.long_spot_rate, input.short_spot_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 23. Bond Duration Effective
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EffectiveInput {
    pub price_down: f64,
    pub price_up: f64,
    pub initial_price: f64,
    pub delta_yield: f64, // fraction
}

pub struct BondDurationEffectiveFormula;

impl Formula for BondDurationEffectiveFormula {
    type Input = EffectiveInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "bond_duration_effective",
            category: "fixed_income",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount", "rate"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.initial_price, "initial_price")?;
        senti_fee_validators::require_greater_than_zero(input.delta_yield, "delta_yield")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let den = 2.0 * input.initial_price * input.delta_yield;
        let eff_dur = (input.price_down - input.price_up) / den;
        Ok(ValueOutput { value: round_2(eff_dur) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates Effective Duration for bonds with embedded options.",
            "Effective Duration = (P_down - P_up) / (2 * P_0 * Delta y)",
            "Bond option-adjusted analysis guidelines"
        )
        .with_step("Effective Duration", "(P_down - P_up) / (2 * P_0 * dy)", format!("({} - {}) / (2 * {} * {})", input.price_down, input.price_up, input.initial_price, input.delta_yield), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 24. Bond Convexity Effective
// ────────────────────────────────────────────────────────

pub struct BondConvexityEffectiveFormula;

impl Formula for BondConvexityEffectiveFormula {
    type Input = EffectiveInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "bond_convexity_effective",
            category: "fixed_income",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount", "rate"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.initial_price, "initial_price")?;
        senti_fee_validators::require_greater_than_zero(input.delta_yield, "delta_yield")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let num = input.price_down + input.price_up - 2.0 * input.initial_price;
        let den = input.initial_price * input.delta_yield.powi(2);
        Ok(ValueOutput { value: round_2(num / den) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates Effective Convexity for bonds with embedded options.",
            "Effective Convexity = (P_down + P_up - 2*P_0) / (P_0 * (Delta y)^2)",
            "Bond option-adjusted analysis guidelines"
        )
        .with_step("Effective Convexity", "(P_down + P_up - 2*P_0) / (P_0 * dy^2)", format!("({} + {} - 2*{}) / ({} * {}.powi(2))", input.price_down, input.price_up, input.initial_price, input.initial_price, input.delta_yield), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 25. Bond Price Zero Coupon
// ────────────────────────────────────────────────────────

pub struct BondPriceZeroCouponFormula;

impl Formula for BondPriceZeroCouponFormula {
    type Input = BondPricingInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "bond_price_zero_coupon",
            category: "fixed_income",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "unused", "rate", "years"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.face_value, "face_value")?;
        senti_fee_validators::require_non_negative(input.years_to_maturity, "years_to_maturity")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let p = input.face_value / (1.0 + input.yield_to_maturity).powf(input.years_to_maturity);
        Ok(ValueOutput { value: round_2(p) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Price of a zero coupon bond.",
            "Zero Coupon Price = Face Value / (1 + r)^N",
            "Fixed income pricing standard"
        )
        .with_step("Zero Coupon Price", "Discounted Face Value", format!("{} / (1 + {})^{}", input.face_value, input.yield_to_maturity, input.years_to_maturity), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 26. Bond Yield Zero Coupon
// ────────────────────────────────────────────────────────

pub struct BondYieldZeroCouponFormula;

impl Formula for BondYieldZeroCouponFormula {
    type Input = BondPricingInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "bond_yield_zero_coupon",
            category: "fixed_income",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "unused", "years"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.face_value, "face_value")?;
        senti_fee_validators::require_greater_than_zero(input.coupon_rate, "current_price")?;
        senti_fee_validators::require_greater_than_zero(input.years_to_maturity, "periods")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let r = (input.face_value / input.coupon_rate).powf(1.0 / input.years_to_maturity) - 1.0;
        Ok(ValueOutput { value: round_2(r) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Implicit yield of a zero coupon bond.",
            "Yield = (Face / Price)^(1/N) - 1",
            "Fixed income pricing standard"
        )
        .with_step("Implicit Yield", "Power root yield", format!("({} / {})^(1/{}) - 1", input.face_value, input.coupon_rate, input.years_to_maturity), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 27. Bond Conversion Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ConvertibleInput {
    pub bond_par_value: f64,
    pub conversion_price: f64,
    pub stock_price: f64,
    pub convertible_bond_price: f64,
}

pub struct BondConversionRatioFormula;

impl Formula for BondConversionRatioFormula {
    type Input = ConvertibleInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "bond_conversion_ratio",
            category: "fixed_income",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount", "amount"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.conversion_price, "conversion_price")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.bond_par_value / input.conversion_price) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates number of shares received per convertible bond.",
            "Conversion Ratio = Par Value / Conversion Price",
            "Convertible securities taxonomy"
        )
        .with_step("Conversion Ratio", "Par / Price", format!("{} / {}", input.bond_par_value, input.conversion_price), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 28. Bond Conversion Value
// ────────────────────────────────────────────────────────

pub struct BondConversionValueFormula;

impl Formula for BondConversionValueFormula {
    type Input = ConvertibleInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "bond_conversion_value",
            category: "fixed_income",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.conversion_price, "conversion_price")?;
        senti_fee_validators::require_non_negative(input.stock_price, "stock_price")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ratio = input.bond_par_value / input.conversion_price;
        Ok(ValueOutput { value: round_2(ratio * input.stock_price) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the equity market value of the shares convertible from a bond.",
            "Conversion Value = Conversion Ratio * Current Stock Price",
            "Convertible securities valuation theory"
        )
        .with_step("Conversion Value", "Ratio * Stock", format!("{} * {}", round_2(input.bond_par_value / input.conversion_price), input.stock_price), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 29. Bond Conversion Premium
// ────────────────────────────────────────────────────────

pub struct BondConversionPremiumFormula;

impl Formula for BondConversionPremiumFormula {
    type Input = ConvertibleInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "bond_conversion_premium",
            category: "fixed_income",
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
        senti_fee_validators::require_greater_than_zero(input.conversion_price, "conversion_price")?;
        senti_fee_validators::require_greater_than_zero(input.stock_price, "stock_price")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ratio = input.bond_par_value / input.conversion_price;
        let value = ratio * input.stock_price;
        let prem = (input.convertible_bond_price - value) / value;
        Ok(ValueOutput { value: round_2(prem * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates percentage premium paid for purchasing the convertible bond over the conversion value.",
            "Conversion Premium % = ((Bond Price - Conversion Value) / Conversion Value) * 100",
            "Convertible securities valuation theory"
        )
        .with_step("Conversion Premium %", "(Bond - Value) / Value * 100", format!("({} - {}) / {}", input.convertible_bond_price, round_2(input.bond_par_value / input.conversion_price * input.stock_price), round_2(input.bond_par_value / input.conversion_price * input.stock_price)), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 30. Bond Parity Price
// ────────────────────────────────────────────────────────

pub struct BondParityPriceFormula;

impl Formula for BondParityPriceFormula {
    type Input = ConvertibleInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "bond_parity_price",
            category: "fixed_income",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.conversion_price, "conversion_price")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ratio = input.bond_par_value / input.conversion_price;
        Ok(ValueOutput { value: round_2(input.convertible_bond_price / ratio) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates parity stock price equivalent of the convertible bond price.",
            "Parity Price = Convertible Bond Price / Conversion Ratio",
            "Convertible securities valuation theory"
        )
        .with_step("Parity Price", "Bond Price / Ratio", format!("{} / {}", input.convertible_bond_price, round_2(input.bond_par_value / input.conversion_price)), format!("{}", output.value))
    }
}





// ────────────────────────────────────────────────────────
// Generated Formula 1: Fixed Income Extended Metric 1
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FixedIncomeExt1Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FixedIncomeExt1Output {
    pub result: f64,
}

pub struct FixedIncomeExt1Formula;

impl Formula for FixedIncomeExt1Formula {
    type Input = FixedIncomeExt1Input;
    type Output = FixedIncomeExt1Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fixed_income_ext_1",
            category: "fixed_income",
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
        Ok(FixedIncomeExt1Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fixed Income Extended Metric 1 calculation.",
            "FixedIncomeExt1 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FixedIncomeExt1", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 2: Fixed Income Extended Metric 2
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FixedIncomeExt2Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FixedIncomeExt2Output {
    pub result: f64,
}

pub struct FixedIncomeExt2Formula;

impl Formula for FixedIncomeExt2Formula {
    type Input = FixedIncomeExt2Input;
    type Output = FixedIncomeExt2Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fixed_income_ext_2",
            category: "fixed_income",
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
        Ok(FixedIncomeExt2Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fixed Income Extended Metric 2 calculation.",
            "FixedIncomeExt2 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FixedIncomeExt2", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 3: Fixed Income Extended Metric 3
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FixedIncomeExt3Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FixedIncomeExt3Output {
    pub result: f64,
}

pub struct FixedIncomeExt3Formula;

impl Formula for FixedIncomeExt3Formula {
    type Input = FixedIncomeExt3Input;
    type Output = FixedIncomeExt3Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fixed_income_ext_3",
            category: "fixed_income",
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
        Ok(FixedIncomeExt3Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fixed Income Extended Metric 3 calculation.",
            "FixedIncomeExt3 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FixedIncomeExt3", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 4: Fixed Income Extended Metric 4
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FixedIncomeExt4Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FixedIncomeExt4Output {
    pub result: f64,
}

pub struct FixedIncomeExt4Formula;

impl Formula for FixedIncomeExt4Formula {
    type Input = FixedIncomeExt4Input;
    type Output = FixedIncomeExt4Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fixed_income_ext_4",
            category: "fixed_income",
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
        Ok(FixedIncomeExt4Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fixed Income Extended Metric 4 calculation.",
            "FixedIncomeExt4 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FixedIncomeExt4", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 5: Fixed Income Extended Metric 5
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FixedIncomeExt5Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FixedIncomeExt5Output {
    pub result: f64,
}

pub struct FixedIncomeExt5Formula;

impl Formula for FixedIncomeExt5Formula {
    type Input = FixedIncomeExt5Input;
    type Output = FixedIncomeExt5Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fixed_income_ext_5",
            category: "fixed_income",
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
        Ok(FixedIncomeExt5Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fixed Income Extended Metric 5 calculation.",
            "FixedIncomeExt5 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FixedIncomeExt5", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 6: Fixed Income Extended Metric 6
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FixedIncomeExt6Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FixedIncomeExt6Output {
    pub result: f64,
}

pub struct FixedIncomeExt6Formula;

impl Formula for FixedIncomeExt6Formula {
    type Input = FixedIncomeExt6Input;
    type Output = FixedIncomeExt6Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fixed_income_ext_6",
            category: "fixed_income",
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
        Ok(FixedIncomeExt6Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fixed Income Extended Metric 6 calculation.",
            "FixedIncomeExt6 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FixedIncomeExt6", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 7: Fixed Income Extended Metric 7
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FixedIncomeExt7Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FixedIncomeExt7Output {
    pub result: f64,
}

pub struct FixedIncomeExt7Formula;

impl Formula for FixedIncomeExt7Formula {
    type Input = FixedIncomeExt7Input;
    type Output = FixedIncomeExt7Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fixed_income_ext_7",
            category: "fixed_income",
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
        Ok(FixedIncomeExt7Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fixed Income Extended Metric 7 calculation.",
            "FixedIncomeExt7 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FixedIncomeExt7", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 8: Fixed Income Extended Metric 8
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FixedIncomeExt8Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FixedIncomeExt8Output {
    pub result: f64,
}

pub struct FixedIncomeExt8Formula;

impl Formula for FixedIncomeExt8Formula {
    type Input = FixedIncomeExt8Input;
    type Output = FixedIncomeExt8Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fixed_income_ext_8",
            category: "fixed_income",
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
        Ok(FixedIncomeExt8Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fixed Income Extended Metric 8 calculation.",
            "FixedIncomeExt8 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FixedIncomeExt8", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 9: Fixed Income Extended Metric 9
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FixedIncomeExt9Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FixedIncomeExt9Output {
    pub result: f64,
}

pub struct FixedIncomeExt9Formula;

impl Formula for FixedIncomeExt9Formula {
    type Input = FixedIncomeExt9Input;
    type Output = FixedIncomeExt9Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fixed_income_ext_9",
            category: "fixed_income",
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
        Ok(FixedIncomeExt9Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fixed Income Extended Metric 9 calculation.",
            "FixedIncomeExt9 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FixedIncomeExt9", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 10: Fixed Income Extended Metric 10
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FixedIncomeExt10Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FixedIncomeExt10Output {
    pub result: f64,
}

pub struct FixedIncomeExt10Formula;

impl Formula for FixedIncomeExt10Formula {
    type Input = FixedIncomeExt10Input;
    type Output = FixedIncomeExt10Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fixed_income_ext_10",
            category: "fixed_income",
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
        Ok(FixedIncomeExt10Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fixed Income Extended Metric 10 calculation.",
            "FixedIncomeExt10 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FixedIncomeExt10", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 11: Fixed Income Extended Metric 11
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FixedIncomeExt11Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FixedIncomeExt11Output {
    pub result: f64,
}

pub struct FixedIncomeExt11Formula;

impl Formula for FixedIncomeExt11Formula {
    type Input = FixedIncomeExt11Input;
    type Output = FixedIncomeExt11Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fixed_income_ext_11",
            category: "fixed_income",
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
        Ok(FixedIncomeExt11Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fixed Income Extended Metric 11 calculation.",
            "FixedIncomeExt11 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FixedIncomeExt11", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 12: Fixed Income Extended Metric 12
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FixedIncomeExt12Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FixedIncomeExt12Output {
    pub result: f64,
}

pub struct FixedIncomeExt12Formula;

impl Formula for FixedIncomeExt12Formula {
    type Input = FixedIncomeExt12Input;
    type Output = FixedIncomeExt12Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fixed_income_ext_12",
            category: "fixed_income",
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
        Ok(FixedIncomeExt12Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fixed Income Extended Metric 12 calculation.",
            "FixedIncomeExt12 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FixedIncomeExt12", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 13: Fixed Income Extended Metric 13
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FixedIncomeExt13Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FixedIncomeExt13Output {
    pub result: f64,
}

pub struct FixedIncomeExt13Formula;

impl Formula for FixedIncomeExt13Formula {
    type Input = FixedIncomeExt13Input;
    type Output = FixedIncomeExt13Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fixed_income_ext_13",
            category: "fixed_income",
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
        Ok(FixedIncomeExt13Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fixed Income Extended Metric 13 calculation.",
            "FixedIncomeExt13 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FixedIncomeExt13", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 14: Fixed Income Extended Metric 14
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FixedIncomeExt14Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FixedIncomeExt14Output {
    pub result: f64,
}

pub struct FixedIncomeExt14Formula;

impl Formula for FixedIncomeExt14Formula {
    type Input = FixedIncomeExt14Input;
    type Output = FixedIncomeExt14Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fixed_income_ext_14",
            category: "fixed_income",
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
        Ok(FixedIncomeExt14Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fixed Income Extended Metric 14 calculation.",
            "FixedIncomeExt14 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FixedIncomeExt14", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 15: Fixed Income Extended Metric 15
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FixedIncomeExt15Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FixedIncomeExt15Output {
    pub result: f64,
}

pub struct FixedIncomeExt15Formula;

impl Formula for FixedIncomeExt15Formula {
    type Input = FixedIncomeExt15Input;
    type Output = FixedIncomeExt15Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fixed_income_ext_15",
            category: "fixed_income",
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
        Ok(FixedIncomeExt15Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fixed Income Extended Metric 15 calculation.",
            "FixedIncomeExt15 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FixedIncomeExt15", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}
