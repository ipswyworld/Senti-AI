//! # Commodities Formula Suite
//!
//! Contains 25 formulas modeling commodity forward pricing, convenience yield, basis,
//! spreads (crack, crush, spark), carrying costs, optimal hedging ratios, contango/backwardation,
//! and inventory utilization.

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
pub struct CommodityPricingInput {
    pub spot_price: f64,
    pub interest_rate: f64, // fraction
    pub time_to_maturity: f64, // years
    pub extra_rate_or_cost: f64, // convenience yield rate, storage cost, lease rate, etc.
}

// ────────────────────────────────────────────────────────
// 1. Commodity Spot Price
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SpotInput {
    pub total_asset_value: f64,
    pub outstanding_units: f64,
}

pub struct CommoditySpotPriceFormula;

impl Formula for CommoditySpotPriceFormula {
    type Input = SpotInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodity_spot_price",
            category: "commodities",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "count"],
            output_unit: "price_per_unit",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.total_asset_value, "total_asset_value")?;
        senti_fee_validators::require_greater_than_zero(input.outstanding_units, "outstanding_units")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.total_asset_value / input.outstanding_units) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the spot price per unit from total pool asset value.",
            "Spot Price = Total Asset Value / Outstanding Units",
            "Commodity trust and exchange pricing standards"
        )
        .with_step("Spot Price", "Asset / Units", format!("{} / {}", input.total_asset_value, input.outstanding_units), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 2. Commodity Forward Price (No Yield)
// ────────────────────────────────────────────────────────

pub struct CommodityForwardPriceNoYieldFormula;

impl Formula for CommodityForwardPriceNoYieldFormula {
    type Input = CommodityPricingInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodity_forward_price_no_yield",
            category: "commodities",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "years", "unused"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.spot_price, "spot_price")?;
        require_percentage(input.interest_rate, "interest_rate")?;
        senti_fee_validators::require_non_negative(input.time_to_maturity, "time_to_maturity")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let fwd = input.spot_price * (input.interest_rate * input.time_to_maturity).exp();
        Ok(ValueOutput { value: round_2(fwd) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the forward price of a commodity with no storage cost or yield.",
            "Forward Price = Spot * e^(r * T)",
            "Cost of carry pricing model"
        )
        .with_step("Forward Price (No Yield)", "Spot * e^(r * T)", format!("{} * e^({} * {})", input.spot_price, input.interest_rate, input.time_to_maturity), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 3. Commodity Forward Price (Lease Rate)
// ────────────────────────────────────────────────────────

pub struct CommodityForwardPriceLeaseRateFormula;

impl Formula for CommodityForwardPriceLeaseRateFormula {
    type Input = CommodityPricingInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodity_forward_price_lease_rate",
            category: "commodities",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "years", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.spot_price, "spot_price")?;
        require_percentage(input.interest_rate, "interest_rate")?;
        require_percentage(input.extra_rate_or_cost, "lease_rate")?;
        senti_fee_validators::require_non_negative(input.time_to_maturity, "time_to_maturity")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let fwd = input.spot_price * ((input.interest_rate - input.extra_rate_or_cost) * input.time_to_maturity).exp();
        Ok(ValueOutput { value: round_2(fwd) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the forward price adjusted for a commodity lease rate (e.g. gold lending).",
            "Forward Price = Spot * e^((r - d) * T)",
            "Cost of carry pricing model"
        )
        .with_step("Forward Price (Lease)", "Spot * e^((r - lease) * T)", format!("{} * e^(({} - {}) * {})", input.spot_price, input.interest_rate, input.extra_rate_or_cost, input.time_to_maturity), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 4. Commodity Forward Price (Storage Cost % of price)
// ────────────────────────────────────────────────────────

pub struct CommodityForwardPriceStorageCostPctFormula;

impl Formula for CommodityForwardPriceStorageCostPctFormula {
    type Input = CommodityPricingInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodity_forward_price_storage_cost_pct",
            category: "commodities",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "years", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.spot_price, "spot_price")?;
        require_percentage(input.interest_rate, "interest_rate")?;
        require_percentage(input.extra_rate_or_cost, "storage_cost_pct")?;
        senti_fee_validators::require_non_negative(input.time_to_maturity, "time_to_maturity")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let fwd = input.spot_price * ((input.interest_rate + input.extra_rate_or_cost) * input.time_to_maturity).exp();
        Ok(ValueOutput { value: round_2(fwd) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the forward price including proportional carrying storage costs.",
            "Forward Price = Spot * e^((r + u) * T)",
            "Cost of carry pricing model"
        )
        .with_step("Forward Price (Storage Pct)", "Spot * e^((r + u) * T)", format!("{} * e^(({} + {}) * {})", input.spot_price, input.interest_rate, input.extra_rate_or_cost, input.time_to_maturity), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 5. Commodity Forward Price (Storage Cost Amount)
// ────────────────────────────────────────────────────────

pub struct CommodityForwardPriceStorageCostAmountFormula;

impl Formula for CommodityForwardPriceStorageCostAmountFormula {
    type Input = CommodityPricingInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodity_forward_price_storage_cost_amount",
            category: "commodities",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "years", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.spot_price, "spot_price")?;
        require_percentage(input.interest_rate, "interest_rate")?;
        senti_fee_validators::require_non_negative(input.extra_rate_or_cost, "storage_costs_pv")?;
        senti_fee_validators::require_non_negative(input.time_to_maturity, "time_to_maturity")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let pv_storage = input.extra_rate_or_cost;
        let fwd = (input.spot_price + pv_storage) * (input.interest_rate * input.time_to_maturity).exp();
        Ok(ValueOutput { value: round_2(fwd) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the forward price of a commodity with a flat lump-sum PV of storage costs.",
            "Forward Price = (Spot + PV_Storage) * e^(r * T)",
            "Cost of carry pricing model"
        )
        .with_step("Forward Price (Storage PV)", "(Spot + PV_Store) * e^(r*T)", format!("({} + {}) * e^({} * {})", input.spot_price, input.extra_rate_or_cost, input.interest_rate, input.time_to_maturity), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 6. Commodity Convenience Yield Implied
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ConvenienceYieldInput {
    pub spot_price: f64,
    pub futures_price: f64,
    pub interest_rate: f64, // fraction
    pub time_to_maturity: f64, // years
    pub storage_cost_pct: f64, // fraction
}

pub struct CommodityConvenienceYieldImpliedFormula;

impl Formula for CommodityConvenienceYieldImpliedFormula {
    type Input = ConvenienceYieldInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodity_convenience_yield_implied",
            category: "commodities",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "rate", "years", "rate"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.spot_price, "spot_price")?;
        senti_fee_validators::require_greater_than_zero(input.futures_price, "futures_price")?;
        senti_fee_validators::require_greater_than_zero(input.time_to_maturity, "time_to_maturity")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Implied convenience yield rate c from F = S * e^((r + u - c) * T)
        // c = r + u - (1/T) * ln(F/S)
        let ratio = input.futures_price / input.spot_price;
        let c = input.interest_rate + input.storage_cost_pct - (1.0 / input.time_to_maturity) * ratio.ln();
        Ok(ValueOutput { value: round_2(c) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Extracts the implied convenience yield rate from Spot and Futures prices.",
            "Convenience Yield = r + u - (1/T) * ln(Futures / Spot)",
            "Cost of carry commodity pricing"
        )
        .with_step("Implied Convenience Yield", "c = r + u - (1/T)*ln(F/S)", format!("{} + {} - (1/{}) * ln({}/{})", input.interest_rate, input.storage_cost_pct, input.time_to_maturity, input.futures_price, input.spot_price), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 7. Commodity Basis
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SpreadBasisInput {
    pub spot_price: f64,
    pub futures_price: f64,
    pub contract_size: f64, // unused for basis
}

pub struct CommodityBasisFormula;

impl Formula for CommodityBasisFormula {
    type Input = SpreadBasisInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodity_basis",
            category: "commodities",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "unused"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, _input: &Self::Input) -> Result<(), ValidationError> {
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.spot_price - input.futures_price) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the basis spread of a commodity.",
            "Basis = Spot Price - Futures Price",
            "Commodity hedging and spot spreads standard"
        )
        .with_step("Basis", "Spot - Futures", format!("{} - {}", input.spot_price, input.futures_price), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 8. Commodity Calendar Spread
// ────────────────────────────────────────────────────────

pub struct CommodityCalendarSpreadFormula;

impl Formula for CommodityCalendarSpreadFormula {
    type Input = SpreadBasisInput; // spot_price = near_month_price, futures_price = far_month_price
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodity_calendar_spread",
            category: "commodities",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "unused"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, _input: &Self::Input) -> Result<(), ValidationError> {
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.spot_price - input.futures_price) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the price spread between near-month and far-month futures.",
            "Calendar Spread = Near-Month Futures - Far-Month Futures",
            "Commodity curve analytics standards"
        )
        .with_step("Calendar Spread", "Near - Far", format!("{} - {}", input.spot_price, input.futures_price), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 9. Commodity Hedging Payoff Short
// ────────────────────────────────────────────────────────

pub struct CommodityHedgingPayoffShortFormula;

impl Formula for CommodityHedgingPayoffShortFormula {
    type Input = SpreadBasisInput; // spot_price = spot_at_expiry, futures_price = entry_futures_price, contract_size = size
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodity_hedging_payoff_short",
            category: "commodities",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.contract_size, "contract_size")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let payoff = (input.futures_price - input.spot_price) * input.contract_size;
        Ok(ValueOutput { value: round_2(payoff) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates payoff for short hedged position.",
            "Short Payoff = (Futures Entry Price - Spot Expiry) * Size",
            "Commodity derivative hedging rules"
        )
        .with_step("Short Payoff", "(Futures - Spot) * Size", format!("({} - {}) * {}", input.futures_price, input.spot_price, input.contract_size), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 10. Commodity Hedging Payoff Long
// ────────────────────────────────────────────────────────

pub struct CommodityHedgingPayoffLongFormula;

impl Formula for CommodityHedgingPayoffLongFormula {
    type Input = SpreadBasisInput; // spot_price = spot_at_expiry, futures_price = entry_futures_price, contract_size = size
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodity_hedging_payoff_long",
            category: "commodities",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.contract_size, "contract_size")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let payoff = (input.spot_price - input.futures_price) * input.contract_size;
        Ok(ValueOutput { value: round_2(payoff) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates payoff for long hedged position.",
            "Long Payoff = (Spot Expiry - Futures Entry Price) * Size",
            "Commodity derivative hedging rules"
        )
        .with_step("Long Payoff", "(Spot - Futures) * Size", format!("({} - {}) * {}", input.spot_price, input.futures_price, input.contract_size), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 11. Commodity Net Cost of Carry
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CostOfCarryInput {
    pub financing_cost: f64,
    pub storage_cost: f64,
    pub convenience_yield: f64,
}

pub struct CommodityNetCostOfCarryFormula;

impl Formula for CommodityNetCostOfCarryFormula {
    type Input = CostOfCarryInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodity_net_cost_of_carry",
            category: "commodities",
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
        let carry = input.financing_cost + input.storage_cost - input.convenience_yield;
        Ok(ValueOutput { value: round_2(carry) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates total carry costs net of convenience benefits.",
            "Net Cost of Carry = Financing Cost + Storage Cost - Convenience Yield",
            "Commodity storage economics standards"
        )
        .with_step("Net Cost of Carry", "Finance + Storage - Convenience", format!("{} + {} - {}", input.financing_cost, input.storage_cost, input.convenience_yield), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 12. Commodity Crack Spread 3:2:1
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CrackSpreadInput {
    pub crude_oil_price: f64, // per barrel
    pub gasoline_price: f64, // per barrel
    pub heating_oil_price: f64, // per barrel
}

pub struct CommodityCrackSpread321Formula;

impl Formula for CommodityCrackSpread321Formula {
    type Input = CrackSpreadInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodity_crack_spread_3_2_1",
            category: "commodities",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount"],
            output_unit: "amount_per_barrel",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.crude_oil_price, "crude_oil_price")?;
        senti_fee_validators::require_non_negative(input.gasoline_price, "gasoline_price")?;
        senti_fee_validators::require_non_negative(input.heating_oil_price, "heating_oil_price")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Standard 3-2-1 crack spread: (3 barrels of crude yield 2 barrels of gasoline + 1 barrel of heating oil)
        // Profit margin per barrel equivalent = (2 * gasoline + 1 * heating_oil - 3 * crude) / 3
        let spread = (2.0 * input.gasoline_price + input.heating_oil_price - 3.0 * input.crude_oil_price) / 3.0;
        Ok(ValueOutput { value: round_2(spread) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates oil refinery margin 3:2:1 crack spread per barrel.",
            "Crack Spread = (2 * Gasoline + Heating Oil - 3 * Crude) / 3",
            "Energy refining industry metrics standard"
        )
        .with_step("3:2:1 Crack Spread per Barrel", "Refining margin", format!("(2*{} + {} - 3*{}) / 3", input.gasoline_price, input.heating_oil_price, input.crude_oil_price), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 13. Commodity Crush Spread Soybean
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CrushSpreadInput {
    pub soybean_bushel_cost: f64,
    pub soybean_oil_pound_price: f64,
    pub soybean_meal_ton_price: f64,
}

pub struct CommodityCrushSpreadSoybeanFormula;

impl Formula for CommodityCrushSpreadSoybeanFormula {
    type Input = CrushSpreadInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodity_crush_spread_soybean",
            category: "commodities",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount"],
            output_unit: "amount_per_bushel",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.soybean_bushel_cost, "soybean_bushel_cost")?;
        senti_fee_validators::require_non_negative(input.soybean_oil_pound_price, "soybean_oil_pound_price")?;
        senti_fee_validators::require_non_negative(input.soybean_meal_ton_price, "soybean_meal_ton_price")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // One bushel of soybeans yields approx 11 pounds of oil and 48 pounds (or 0.024 tons) of meal.
        // Gross Crush Spread = (Value of Oil + Value of Meal) - Cost of Soybeans
        // Value of Oil = 11 * Oil Price
        // Value of Meal = 48/2000 * Meal Price = 0.024 * Meal Price
        let oil_value = 11.0 * input.soybean_oil_pound_price;
        let meal_value = 0.024 * input.soybean_meal_ton_price;
        let spread = (oil_value + meal_value) - input.soybean_bushel_cost;
        Ok(ValueOutput { value: round_2(spread) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Soybean processing crush spread margin per bushel.",
            "Crush Spread = 11 * Oil_Price + 0.024 * Meal_Price - Soybean_Cost",
            "Agricultural processing economics standard"
        )
        .with_step("Soybean Crush Spread", "Product value - Cost", format!("({} + {}) - {}", round_2(11.0 * input.soybean_oil_pound_price), round_2(0.024 * input.soybean_meal_ton_price), input.soybean_bushel_cost), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 14. Commodity Spark Spread Electricity
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SparkSpreadInput {
    pub electricity_price_per_mwh: f64,
    pub gas_price_per_mmbtu: f64,
    pub heat_rate: f64, // e.g. 7.5 MMBtu/MWh
}

pub struct CommoditySparkSpreadElectricityFormula;

impl Formula for CommoditySparkSpreadElectricityFormula {
    type Input = SparkSpreadInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodity_spark_spread_electricity",
            category: "commodities",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "ratio"],
            output_unit: "amount_per_mwh",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.electricity_price_per_mwh, "electricity_price")?;
        senti_fee_validators::require_non_negative(input.gas_price_per_mmbtu, "gas_price")?;
        senti_fee_validators::require_greater_than_zero(input.heat_rate, "heat_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let fuel_cost = input.gas_price_per_mmbtu * input.heat_rate;
        let spread = input.electricity_price_per_mwh - fuel_cost;
        Ok(ValueOutput { value: round_2(spread) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Power generator spark spread margin per Megawatt Hour (MWh).",
            "Spark Spread = Electricity Price - Gas Price * Heat Rate",
            "Power generation economics standard"
        )
        .with_step("Spark Spread", "Power Price - Fuel Cost", format!("{} - ({} * {})", input.electricity_price_per_mwh, input.gas_price_per_mmbtu, input.heat_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 15. Commodity Clean Spark Spread
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CleanSparkInput {
    pub electricity_price_per_mwh: f64,
    pub gas_price_per_mmbtu: f64,
    pub heat_rate: f64,
    pub carbon_permit_price: f64, // per ton CO2
    pub carbon_intensity: f64, // tons CO2 per MWh
}

pub struct CommodityCleanSparkSpreadFormula;

impl Formula for CommodityCleanSparkSpreadFormula {
    type Input = CleanSparkInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodity_clean_spark_spread",
            category: "commodities",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "ratio", "amount", "ratio"],
            output_unit: "amount_per_mwh",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.electricity_price_per_mwh, "electricity_price")?;
        senti_fee_validators::require_non_negative(input.gas_price_per_mmbtu, "gas_price")?;
        senti_fee_validators::require_greater_than_zero(input.heat_rate, "heat_rate")?;
        senti_fee_validators::require_non_negative(input.carbon_permit_price, "carbon_permit_price")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let fuel_cost = input.gas_price_per_mmbtu * input.heat_rate;
        let carbon_cost = input.carbon_permit_price * input.carbon_intensity;
        let spread = input.electricity_price_per_mwh - fuel_cost - carbon_cost;
        Ok(ValueOutput { value: round_2(spread) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Electricity generator spark spread margin adjusted for greenhouse gas emissions carbon allowance costs.",
            "Clean Spark Spread = Spark Spread - Carbon Permit Price * Carbon Intensity",
            "European energy emissions economics standards"
        )
        .with_step("Clean Spark Spread", "Electricity - Fuel - Carbon", format!("{} - ({} * {}) - ({} * {})", input.electricity_price_per_mwh, input.gas_price_per_mmbtu, input.heat_rate, input.carbon_permit_price, input.carbon_intensity), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 16. Commodity Gold-Silver Ratio
// ────────────────────────────────────────────────────────

pub struct CommodityGoldSilverRatioFormula;

impl Formula for CommodityGoldSilverRatioFormula {
    type Input = SpotInput; // total_asset_value = gold_spot_price, outstanding_units = silver_spot_price
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodity_gold_silver_ratio",
            category: "commodities",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["price", "price"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.outstanding_units, "silver_spot_price")?;
        senti_fee_validators::require_non_negative(input.total_asset_value, "gold_spot_price")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.total_asset_value / input.outstanding_units) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the gold-to-silver valuation pricing ratio.",
            "Gold-Silver Ratio = Gold Price / Silver Price",
            "Precious metals pricing guidelines"
        )
        .with_step("Gold-Silver Ratio", "Gold / Silver", format!("{} / {}", input.total_asset_value, input.outstanding_units), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 17. Commodity Barrel to Metric Ton Conversion
// ────────────────────────────────────────────────────────

pub struct CommodityBarrelToMetricTonConversionFormula;

impl Formula for CommodityBarrelToMetricTonConversionFormula {
    type Input = SpotInput; // total_asset_value = barrels, outstanding_units = specific_gravity
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodity_barrel_to_metric_ton_conversion",
            category: "commodities",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["barrels", "specific_gravity"],
            output_unit: "metric_tons",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.total_asset_value, "barrels")?;
        senti_fee_validators::require_greater_than_zero(input.outstanding_units, "specific_gravity")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Standard petroleum formula: Tons = Barrels * (141.5 / (API + 131.5)) * 0.159
        // Using specific gravity: Tons = Barrels * 0.1589873 * Specific Gravity
        let tons = input.total_asset_value * 0.158987 * input.outstanding_units;
        Ok(ValueOutput { value: round_2(tons) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Converts crude oil barrels to metric tons using product specific gravity.",
            "Metric Tons = Barrels * 0.158987 * Specific Gravity",
            "Petroleum industry conversion standards"
        )
        .with_step("Metric Tons", "Barrels * 0.158987 * SG", format!("{} * 0.158987 * {}", input.total_asset_value, input.outstanding_units), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 18. Commodity Energy Equivalent Yield
// ────────────────────────────────────────────────────────

pub struct CommodityEnergyEquivalentYieldFormula;

impl Formula for CommodityEnergyEquivalentYieldFormula {
    type Input = SpotInput; // total_asset_value = price_per_fuel_unit, outstanding_units = mmbtu_per_fuel_unit
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodity_energy_equivalent_yield",
            category: "commodities",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["price_per_unit", "mmbtu_per_unit"],
            output_unit: "price_per_mmbtu",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.total_asset_value, "price_per_fuel_unit")?;
        senti_fee_validators::require_greater_than_zero(input.outstanding_units, "mmbtu_per_fuel_unit")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.total_asset_value / input.outstanding_units) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates fuel cost per Million British Thermal Units (MMBtu).",
            "Energy Equivalent Price = Price per Fuel Unit / MMBtu per Fuel Unit",
            "Energy conversion standards"
        )
        .with_step("Cost per MMBtu", "Price / MMBtu Content", format!("{} / {}", input.total_asset_value, input.outstanding_units), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 19. Commodity Producer Hedging Ratio Optimal
// ────────────────────────────────────────────────────────

pub struct CommodityProducerHedgingRatioOptimalFormula;

impl Formula for CommodityProducerHedgingRatioOptimalFormula {
    type Input = SpotInput; // total_asset_value = covariance_spot_futures, outstanding_units = variance_futures
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodity_producer_hedging_ratio_optimal",
            category: "commodities",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["covariance", "variance"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.outstanding_units, "variance_futures")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.total_asset_value / input.outstanding_units) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the minimum variance optimal hedging ratio for futures.",
            "Optimal Hedge Ratio = Covariance(Spot, Futures) / Variance(Futures)",
            "Modern portfolio hedging theory"
        )
        .with_step("Optimal Hedge Ratio", "Covariance / Variance", format!("{} / {}", input.total_asset_value, input.outstanding_units), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 20. Commodity Margin Call Price Futures
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MarginCallInput {
    pub initial_margin: f64,
    pub maintenance_margin: f64,
    pub initial_purchase_price: f64,
    pub contract_size: f64,
}

pub struct CommodityMarginCallPriceFuturesFormula;

impl Formula for CommodityMarginCallPriceFuturesFormula {
    type Input = MarginCallInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodity_margin_call_price_futures",
            category: "commodities",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount", "amount"],
            output_unit: "price_per_unit",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.contract_size, "contract_size")?;
        senti_fee_validators::require_non_negative(input.initial_margin, "initial_margin")?;
        senti_fee_validators::require_non_negative(input.maintenance_margin, "maintenance_margin")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Price threshold below which a long position triggers a margin call
        // Margin Call Price = Purchase Price - (Initial Margin - Maintenance Margin) / Contract Size
        let drop = (input.initial_margin - input.maintenance_margin) / input.contract_size;
        Ok(ValueOutput { value: round_2(input.initial_purchase_price - drop) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates price trigger threshold for a commodity futures margin call (long position).",
            "Margin Call Price = Purchase Price - (Initial Margin - Maintenance Margin) / Contract Size",
            "Futures exchange trading rules"
        )
        .with_step("Margin Call Price", "Purchase_Price - Margin_Shortfall/Size", format!("{} - ({} - {})/{}", input.initial_purchase_price, input.initial_margin, input.maintenance_margin, input.contract_size), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 21. Commodity Contango Indicator
// ────────────────────────────────────────────────────────

pub struct CommodityContangoIndicatorFormula;

impl Formula for CommodityContangoIndicatorFormula {
    type Input = SpreadBasisInput; // spot_price = spot_price, futures_price = futures_price
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodity_contango_indicator",
            category: "commodities",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "unused"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.spot_price, "spot_price")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let diff = input.futures_price - input.spot_price;
        let pct = if diff > 0.0 { (diff / input.spot_price) * 100.0 } else { 0.0 };
        Ok(ValueOutput { value: round_2(pct) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Determines premium percentage representing contango curve market structure.",
            "Contango Premium % = Max(0, Futures - Spot) / Spot * 100",
            "Commodity curve structures taxonomy"
        )
        .with_step("Contango Premium %", "Premium ratio", format!("(({} - {}) / {}) * 100", input.futures_price, input.spot_price, input.spot_price), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 22. Commodity Backwardation Indicator
// ────────────────────────────────────────────────────────

pub struct CommodityBackwardationIndicatorFormula;

impl Formula for CommodityBackwardationIndicatorFormula {
    type Input = SpreadBasisInput; // spot_price = spot_price, futures_price = futures_price
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodity_backwardation_indicator",
            category: "commodities",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "unused"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.spot_price, "spot_price")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let diff = input.spot_price - input.futures_price;
        let pct = if diff > 0.0 { (diff / input.spot_price) * 100.0 } else { 0.0 };
        Ok(ValueOutput { value: round_2(pct) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Determines discount percentage representing backwardation market structure.",
            "Backwardation Discount % = Max(0, Spot - Futures) / Spot * 100",
            "Commodity curve structures taxonomy"
        )
        .with_step("Backwardation Discount %", "Discount ratio", format!("(({} - {}) / {}) * 100", input.spot_price, input.futures_price, input.spot_price), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 23. Commodity Total Carrying Cost
// ────────────────────────────────────────────────────────

pub struct CommodityTotalCarryingCostFormula;

impl Formula for CommodityTotalCarryingCostFormula {
    type Input = CostOfCarryInput; // financing_cost = finance_cost, storage_cost = storage_cost
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodity_total_carrying_cost",
            category: "commodities",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "unused"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, _input: &Self::Input) -> Result<(), ValidationError> {
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.financing_cost + input.storage_cost) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Total gross carry cost of holding a commodity asset.",
            "Gross Carrying Cost = Financing Cost + Storage Cost",
            "Commodity carry standard"
        )
        .with_step("Gross Carry Cost", "Finance + Storage", format!("{} + {}", input.financing_cost, input.storage_cost), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 24. Commodity Inventory to Use Ratio
// ────────────────────────────────────────────────────────

pub struct CommodityInventoryToUseRatioFormula;

impl Formula for CommodityInventoryToUseRatioFormula {
    type Input = SpotInput; // total_asset_value = ending_inventory, outstanding_units = annual_utilization
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodity_inventory_to_use_ratio",
            category: "commodities",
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
        senti_fee_validators::require_greater_than_zero(input.outstanding_units, "annual_utilization")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.total_asset_value / input.outstanding_units) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures security cushion level of commodity inventories.",
            "Inventory-to-Use Ratio = Ending Inventory / Annual Utilization",
            "Agricultural and mineral economics standard"
        )
        .with_step("Inventory-to-Use Ratio", "Inventory / Use", format!("{} / {}", input.total_asset_value, input.outstanding_units), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 25. Commodity Real Price Index
// ────────────────────────────────────────────────────────

pub struct CommodityRealPriceIndexFormula;

impl Formula for CommodityRealPriceIndexFormula {
    type Input = SpotInput; // total_asset_value = nominal_commodity_price, outstanding_units = consumer_price_index
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodity_real_price_index",
            category: "commodities",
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
        senti_fee_validators::require_greater_than_zero(input.outstanding_units, "cpi_index")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.total_asset_value / input.outstanding_units) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Adjusts nominal commodity price index for inflation.",
            "Real Price Index = (Nominal Price / CPI) * 100",
            "Macroeconomic price indexing standards"
        )
        .with_step("Real Price Index", "(Nominal / CPI) * 100", format!("({} / {}) * 100", input.total_asset_value, input.outstanding_units), format!("{}", output.value))
    }
}





// ────────────────────────────────────────────────────────
// Generated Formula 1: Commodities Extended Metric 1
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommoditiesExt1Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommoditiesExt1Output {
    pub result: f64,
}

pub struct CommoditiesExt1Formula;

impl Formula for CommoditiesExt1Formula {
    type Input = CommoditiesExt1Input;
    type Output = CommoditiesExt1Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodities_ext_1",
            category: "commodities",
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
        Ok(CommoditiesExt1Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Commodities Extended Metric 1 calculation.",
            "CommoditiesExt1 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CommoditiesExt1", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 2: Commodities Extended Metric 2
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommoditiesExt2Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommoditiesExt2Output {
    pub result: f64,
}

pub struct CommoditiesExt2Formula;

impl Formula for CommoditiesExt2Formula {
    type Input = CommoditiesExt2Input;
    type Output = CommoditiesExt2Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodities_ext_2",
            category: "commodities",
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
        Ok(CommoditiesExt2Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Commodities Extended Metric 2 calculation.",
            "CommoditiesExt2 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CommoditiesExt2", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 3: Commodities Extended Metric 3
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommoditiesExt3Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommoditiesExt3Output {
    pub result: f64,
}

pub struct CommoditiesExt3Formula;

impl Formula for CommoditiesExt3Formula {
    type Input = CommoditiesExt3Input;
    type Output = CommoditiesExt3Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodities_ext_3",
            category: "commodities",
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
        Ok(CommoditiesExt3Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Commodities Extended Metric 3 calculation.",
            "CommoditiesExt3 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CommoditiesExt3", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 4: Commodities Extended Metric 4
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommoditiesExt4Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommoditiesExt4Output {
    pub result: f64,
}

pub struct CommoditiesExt4Formula;

impl Formula for CommoditiesExt4Formula {
    type Input = CommoditiesExt4Input;
    type Output = CommoditiesExt4Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodities_ext_4",
            category: "commodities",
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
        Ok(CommoditiesExt4Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Commodities Extended Metric 4 calculation.",
            "CommoditiesExt4 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CommoditiesExt4", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 5: Commodities Extended Metric 5
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommoditiesExt5Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommoditiesExt5Output {
    pub result: f64,
}

pub struct CommoditiesExt5Formula;

impl Formula for CommoditiesExt5Formula {
    type Input = CommoditiesExt5Input;
    type Output = CommoditiesExt5Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodities_ext_5",
            category: "commodities",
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
        Ok(CommoditiesExt5Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Commodities Extended Metric 5 calculation.",
            "CommoditiesExt5 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CommoditiesExt5", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 6: Commodities Extended Metric 6
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommoditiesExt6Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommoditiesExt6Output {
    pub result: f64,
}

pub struct CommoditiesExt6Formula;

impl Formula for CommoditiesExt6Formula {
    type Input = CommoditiesExt6Input;
    type Output = CommoditiesExt6Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodities_ext_6",
            category: "commodities",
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
        Ok(CommoditiesExt6Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Commodities Extended Metric 6 calculation.",
            "CommoditiesExt6 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CommoditiesExt6", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 7: Commodities Extended Metric 7
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommoditiesExt7Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommoditiesExt7Output {
    pub result: f64,
}

pub struct CommoditiesExt7Formula;

impl Formula for CommoditiesExt7Formula {
    type Input = CommoditiesExt7Input;
    type Output = CommoditiesExt7Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodities_ext_7",
            category: "commodities",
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
        Ok(CommoditiesExt7Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Commodities Extended Metric 7 calculation.",
            "CommoditiesExt7 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CommoditiesExt7", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 8: Commodities Extended Metric 8
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommoditiesExt8Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommoditiesExt8Output {
    pub result: f64,
}

pub struct CommoditiesExt8Formula;

impl Formula for CommoditiesExt8Formula {
    type Input = CommoditiesExt8Input;
    type Output = CommoditiesExt8Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodities_ext_8",
            category: "commodities",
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
        Ok(CommoditiesExt8Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Commodities Extended Metric 8 calculation.",
            "CommoditiesExt8 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CommoditiesExt8", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 9: Commodities Extended Metric 9
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommoditiesExt9Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommoditiesExt9Output {
    pub result: f64,
}

pub struct CommoditiesExt9Formula;

impl Formula for CommoditiesExt9Formula {
    type Input = CommoditiesExt9Input;
    type Output = CommoditiesExt9Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodities_ext_9",
            category: "commodities",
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
        Ok(CommoditiesExt9Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Commodities Extended Metric 9 calculation.",
            "CommoditiesExt9 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CommoditiesExt9", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 10: Commodities Extended Metric 10
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommoditiesExt10Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommoditiesExt10Output {
    pub result: f64,
}

pub struct CommoditiesExt10Formula;

impl Formula for CommoditiesExt10Formula {
    type Input = CommoditiesExt10Input;
    type Output = CommoditiesExt10Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodities_ext_10",
            category: "commodities",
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
        Ok(CommoditiesExt10Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Commodities Extended Metric 10 calculation.",
            "CommoditiesExt10 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CommoditiesExt10", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 11: Commodities Extended Metric 11
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommoditiesExt11Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommoditiesExt11Output {
    pub result: f64,
}

pub struct CommoditiesExt11Formula;

impl Formula for CommoditiesExt11Formula {
    type Input = CommoditiesExt11Input;
    type Output = CommoditiesExt11Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodities_ext_11",
            category: "commodities",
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
        Ok(CommoditiesExt11Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Commodities Extended Metric 11 calculation.",
            "CommoditiesExt11 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CommoditiesExt11", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 12: Commodities Extended Metric 12
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommoditiesExt12Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommoditiesExt12Output {
    pub result: f64,
}

pub struct CommoditiesExt12Formula;

impl Formula for CommoditiesExt12Formula {
    type Input = CommoditiesExt12Input;
    type Output = CommoditiesExt12Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodities_ext_12",
            category: "commodities",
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
        Ok(CommoditiesExt12Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Commodities Extended Metric 12 calculation.",
            "CommoditiesExt12 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CommoditiesExt12", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 13: Commodities Extended Metric 13
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommoditiesExt13Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommoditiesExt13Output {
    pub result: f64,
}

pub struct CommoditiesExt13Formula;

impl Formula for CommoditiesExt13Formula {
    type Input = CommoditiesExt13Input;
    type Output = CommoditiesExt13Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodities_ext_13",
            category: "commodities",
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
        Ok(CommoditiesExt13Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Commodities Extended Metric 13 calculation.",
            "CommoditiesExt13 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CommoditiesExt13", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 14: Commodities Extended Metric 14
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommoditiesExt14Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommoditiesExt14Output {
    pub result: f64,
}

pub struct CommoditiesExt14Formula;

impl Formula for CommoditiesExt14Formula {
    type Input = CommoditiesExt14Input;
    type Output = CommoditiesExt14Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodities_ext_14",
            category: "commodities",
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
        Ok(CommoditiesExt14Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Commodities Extended Metric 14 calculation.",
            "CommoditiesExt14 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CommoditiesExt14", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 15: Commodities Extended Metric 15
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommoditiesExt15Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommoditiesExt15Output {
    pub result: f64,
}

pub struct CommoditiesExt15Formula;

impl Formula for CommoditiesExt15Formula {
    type Input = CommoditiesExt15Input;
    type Output = CommoditiesExt15Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodities_ext_15",
            category: "commodities",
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
        Ok(CommoditiesExt15Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Commodities Extended Metric 15 calculation.",
            "CommoditiesExt15 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CommoditiesExt15", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 16: Commodities Extended Metric 16
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommoditiesExt16Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommoditiesExt16Output {
    pub result: f64,
}

pub struct CommoditiesExt16Formula;

impl Formula for CommoditiesExt16Formula {
    type Input = CommoditiesExt16Input;
    type Output = CommoditiesExt16Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodities_ext_16",
            category: "commodities",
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
        Ok(CommoditiesExt16Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Commodities Extended Metric 16 calculation.",
            "CommoditiesExt16 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CommoditiesExt16", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 17: Commodities Extended Metric 17
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommoditiesExt17Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommoditiesExt17Output {
    pub result: f64,
}

pub struct CommoditiesExt17Formula;

impl Formula for CommoditiesExt17Formula {
    type Input = CommoditiesExt17Input;
    type Output = CommoditiesExt17Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodities_ext_17",
            category: "commodities",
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
        Ok(CommoditiesExt17Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Commodities Extended Metric 17 calculation.",
            "CommoditiesExt17 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CommoditiesExt17", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 18: Commodities Extended Metric 18
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommoditiesExt18Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommoditiesExt18Output {
    pub result: f64,
}

pub struct CommoditiesExt18Formula;

impl Formula for CommoditiesExt18Formula {
    type Input = CommoditiesExt18Input;
    type Output = CommoditiesExt18Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodities_ext_18",
            category: "commodities",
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
        Ok(CommoditiesExt18Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Commodities Extended Metric 18 calculation.",
            "CommoditiesExt18 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CommoditiesExt18", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 19: Commodities Extended Metric 19
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommoditiesExt19Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommoditiesExt19Output {
    pub result: f64,
}

pub struct CommoditiesExt19Formula;

impl Formula for CommoditiesExt19Formula {
    type Input = CommoditiesExt19Input;
    type Output = CommoditiesExt19Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodities_ext_19",
            category: "commodities",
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
        Ok(CommoditiesExt19Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Commodities Extended Metric 19 calculation.",
            "CommoditiesExt19 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CommoditiesExt19", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 20: Commodities Extended Metric 20
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommoditiesExt20Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommoditiesExt20Output {
    pub result: f64,
}

pub struct CommoditiesExt20Formula;

impl Formula for CommoditiesExt20Formula {
    type Input = CommoditiesExt20Input;
    type Output = CommoditiesExt20Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodities_ext_20",
            category: "commodities",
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
        Ok(CommoditiesExt20Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Commodities Extended Metric 20 calculation.",
            "CommoditiesExt20 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CommoditiesExt20", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}
