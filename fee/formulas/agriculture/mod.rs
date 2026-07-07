//! # Agriculture Finance Formula Suite
//! 
//! Contains 15 mathematical models for crop yield risk premiums, seasonal lending,
//! warehouse receipt valuation, crop insurance, production economics, and livestock FCR.

use serde::{Serialize, Deserialize};
use senti_fee_engine::{Formula, FormulaMetadata, ValidationError, ComputeError, Explanation, Jurisdiction};

// ────────────────────────────────────────────────────────
// 1. Crop Yield Risk Premium
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CropYieldRiskInput {
    pub historical_average_yield: f64, // e.g. bags per acre
    pub yield_standard_deviation: f64,
    pub risk_aversion_factor: f64, // typically 0.1 to 0.5
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CropYieldRiskOutput {
    pub risk_adjusted_expected_yield: f64,
    pub risk_premium_yield: f64,
}

pub struct CropYieldRiskFormula;

impl Formula for CropYieldRiskFormula {
    type Input = CropYieldRiskInput;
    type Output = CropYieldRiskOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "crop_yield_risk_premium",
            category: "agriculture",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["number", "number", "number"],
            output_unit: "number",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.historical_average_yield, "historical_average_yield")?;
        senti_fee_validators::require_non_negative(input.yield_standard_deviation, "yield_standard_deviation")?;
        senti_fee_validators::require_non_negative(input.risk_aversion_factor, "risk_aversion_factor")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let premium = input.yield_standard_deviation * input.risk_aversion_factor;
        let adj_yield = (input.historical_average_yield - premium).max(0.0);

        Ok(CropYieldRiskOutput {
            risk_adjusted_expected_yield: (adj_yield * 100.0).round() / 100.0,
            risk_premium_yield: (premium * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Crop Yield Risk Premium discounts expected farm yield based on historical variance and underwriting risk aversion.",
            "RiskPremium = YieldStdDev * RiskAversionFactor; AdjustedYield = AverageYield - RiskPremium",
            "Agricultural actuarial risk standards"
        )
        .with_step("Adjusted Yield", "Average - Premium", format!("{} - {}", input.historical_average_yield, output.risk_premium_yield), format!("{}", output.risk_adjusted_expected_yield))
    }
}

// ────────────────────────────────────────────────────────
// 2. Seasonal Crop Loan Interest Rate
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SeasonalLoanRateInput {
    pub base_lending_rate_pct: f64,
    pub yield_risk_premium_pct: f64,
    pub weather_anomaly_markup_pct: f64, // additional risk markup for El Nino / drought forecast
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SeasonalLoanRateOutput {
    pub final_loan_rate_pct: f64,
}

pub struct SeasonalLoanRateFormula;

impl Formula for SeasonalLoanRateFormula {
    type Input = SeasonalLoanRateInput;
    type Output = SeasonalLoanRateOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "seasonal_crop_loan_rate",
            category: "agriculture",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percent", "percent", "percent"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.base_lending_rate_pct, "base_lending_rate_pct")?;
        senti_fee_validators::require_non_negative(input.yield_risk_premium_pct, "yield_risk_premium_pct")?;
        senti_fee_validators::require_non_negative(input.weather_anomaly_markup_pct, "weather_anomaly_markup_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let rate = input.base_lending_rate_pct + input.yield_risk_premium_pct + input.weather_anomaly_markup_pct;
        Ok(SeasonalLoanRateOutput { final_loan_rate_pct: (rate * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Seasonal Crop Loan Interest Rate aggregates base interest with agricultural risk premiums.",
            "FinalRate = BaseRate + YieldRiskPremium + WeatherAnomalyMarkup",
            "Agri-lending risk adjustment principles"
        )
        .with_step("Final Loan Rate %", "Base + Risk + Weather", format!("{} + {} + {}", input.base_lending_rate_pct, input.yield_risk_premium_pct, input.weather_anomaly_markup_pct), format!("{}%", output.final_loan_rate_pct))
    }
}

// ────────────────────────────────────────────────────────
// 3. Crop Revenue Insurance Payout
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CropInsuranceInput {
    pub expected_yield: f64,
    pub coverage_pct: f64, // e.g. 75.0%
    pub established_price_per_unit: f64,
    pub actual_yield_harvested: f64,
    pub actual_harvest_market_price: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CropInsuranceOutput {
    pub guaranteed_revenue: f64,
    pub actual_revenue: f64,
    pub payout_amount: f64,
}

pub struct CropInsuranceFormula;

impl Formula for CropInsuranceFormula {
    type Input = CropInsuranceInput;
    type Output = CropInsuranceOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "crop_revenue_insurance_payout",
            category: "agriculture",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["number", "percent", "amount", "number", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.expected_yield, "expected_yield")?;
        senti_fee_validators::require_greater_than_zero(input.established_price_per_unit, "established_price_per_unit")?;
        if input.coverage_pct < 0.0 || input.coverage_pct > 100.0 {
            return Err(ValidationError::new("coverage_pct must be between 0.0 and 100.0"));
        }
        senti_fee_validators::require_non_negative(input.actual_yield_harvested, "actual_yield_harvested")?;
        senti_fee_validators::require_non_negative(input.actual_harvest_market_price, "actual_harvest_market_price")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let guaranteed = input.expected_yield * (input.coverage_pct / 100.0) * input.established_price_per_unit;
        let actual = input.actual_yield_harvested * input.actual_harvest_market_price;
        let payout = (guaranteed - actual).max(0.0);

        Ok(CropInsuranceOutput {
            guaranteed_revenue: (guaranteed * 100.0).round() / 100.0,
            actual_revenue: (actual * 100.0).round() / 100.0,
            payout_amount: (payout * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Crop Revenue Insurance Payout calculates indemnity due to farmers if actual revenues fall below guaranteed coverage floor.",
            "GuaranteedRevenue = ExpectedYield * CoveragePct * EstablishedPrice; Payout = Max(0, Guaranteed - Actual)",
            "USDA Risk Management Agency Standard"
        )
        .with_step("Guaranteed Revenue", "Yield * Cover * Price", format!("{} * {}% * {}", input.expected_yield, input.coverage_pct, input.established_price_per_unit), format!("{}", output.guaranteed_revenue))
        .with_step("Indemnity Payout", "Max(0, Guaranteed - Actual)", format!("Max(0, {} - {})", output.guaranteed_revenue, output.actual_revenue), format!("{}", output.payout_amount))
    }
}

// ────────────────────────────────────────────────────────
// 4. Grain Warehouse Receipt Valuation
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WarehouseReceiptInput {
    pub quantity_metric_tons: f64,
    pub grade_quality_discount_pct: f64, // e.g. 5% discount for moisture content
    pub spot_market_price_per_ton: f64,
    pub monthly_storage_fee_per_ton: f64,
    pub months_stored: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WarehouseReceiptOutput {
    pub gross_value: f64,
    pub total_storage_fees: f64,
    pub net_collateral_value: f64,
}

pub struct WarehouseReceiptFormula;

impl Formula for WarehouseReceiptFormula {
    type Input = WarehouseReceiptInput;
    type Output = WarehouseReceiptOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "grain_warehouse_receipt_valuation",
            category: "agriculture",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["number", "percent", "amount", "amount", "number"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.quantity_metric_tons, "quantity_metric_tons")?;
        senti_fee_validators::require_non_negative(input.grade_quality_discount_pct, "grade_quality_discount_pct")?;
        senti_fee_validators::require_non_negative(input.spot_market_price_per_ton, "spot_market_price_per_ton")?;
        senti_fee_validators::require_non_negative(input.monthly_storage_fee_per_ton, "monthly_storage_fee_per_ton")?;
        senti_fee_validators::require_non_negative(input.months_stored, "months_stored")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let quality_multiplier = 1.0 - (input.grade_quality_discount_pct / 100.0);
        let gross = input.quantity_metric_tons * quality_multiplier * input.spot_market_price_per_ton;
        let fees = input.quantity_metric_tons * input.monthly_storage_fee_per_ton * input.months_stored;
        let net = (gross - fees).max(0.0);

        Ok(WarehouseReceiptOutput {
            gross_value: (gross * 100.0).round() / 100.0,
            total_storage_fees: (fees * 100.0).round() / 100.0,
            net_collateral_value: (net * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, _input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Grain Warehouse Receipt Valuation computes net collateral value of stored crops after quality discounts and accrued storage fees.",
            "Gross = Tons * (1 - Discount) * Price; StorageFees = Tons * MonthlyFee * Months; NetValue = Gross - StorageFees",
            "Warehouse Receipt System (WRS) lending standard"
        )
        .with_step("Net Collateral Value", "Gross - StorageFees", format!("{} - {}", output.gross_value, output.total_storage_fees), format!("{}", output.net_collateral_value))
    }
}

// ────────────────────────────────────────────────────────
// 5. Warehouse Receipt Advance Loan Amount
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WarehouseAdvanceInput {
    pub net_collateral_value: f64,
    pub advance_rate_pct: f64, // e.g. 60.0% to 80.0% LTV
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WarehouseAdvanceOutput {
    pub maximum_loan_advance: f64,
}

pub struct WarehouseAdvanceFormula;

impl Formula for WarehouseAdvanceFormula {
    type Input = WarehouseAdvanceInput;
    type Output = WarehouseAdvanceOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "warehouse_receipt_loan_advance",
            category: "agriculture",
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
        senti_fee_validators::require_non_negative(input.net_collateral_value, "net_collateral_value")?;
        if input.advance_rate_pct < 0.0 || input.advance_rate_pct > 100.0 {
            return Err(ValidationError::new("advance_rate_pct must be between 0.0 and 100.0"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let max_loan = input.net_collateral_value * (input.advance_rate_pct / 100.0);
        Ok(WarehouseAdvanceOutput { maximum_loan_advance: (max_loan * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Warehouse Receipt Advance Loan computes maximum credit availability on warehouse stored commodity crop collateral.",
            "MaximumAdvance = NetCollateralValue * AdvanceRate",
            "Warehouse Receipt System (WRS) lending standard"
        )
        .with_step("Maximum Advance", "NetCollateral * AdvanceRate", format!("{} * {}%", input.net_collateral_value, input.advance_rate_pct), format!("{}", output.maximum_loan_advance))
    }
}

// ────────────────────────────────────────────────────────
// 6. Storage Cost Accrual
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StorageCostInput {
    pub quantity_metric_tons: f64,
    pub daily_storage_rate_per_ton: f64,
    pub days_stored: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StorageCostOutput {
    pub accrued_storage_cost: f64,
}

pub struct StorageCostFormula;

impl Formula for StorageCostFormula {
    type Input = StorageCostInput;
    type Output = StorageCostOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "crop_storage_cost_accrual",
            category: "agriculture",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["number", "amount", "number"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.quantity_metric_tons, "quantity_metric_tons")?;
        senti_fee_validators::require_non_negative(input.daily_storage_rate_per_ton, "daily_storage_rate_per_ton")?;
        senti_fee_validators::require_non_negative(input.days_stored, "days_stored")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let total = input.quantity_metric_tons * input.daily_storage_rate_per_ton * input.days_stored;
        Ok(StorageCostOutput { accrued_storage_cost: (total * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Storage Cost Accrual calculates standard commercial grain silo holding fees.",
            "AccruedCost = Quantity * DailyRate * Days",
            "Warehouse storage lease standards"
        )
        .with_step("Accrued Storage Cost", "Qty * Rate * Days", format!("{} * {} * {}", input.quantity_metric_tons, input.daily_storage_rate_per_ton, input.days_stored), format!("{}", output.accrued_storage_cost))
    }
}

// ────────────────────────────────────────────────────────
// 7. Cost-of-Production Margin
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CostOfProductionInput {
    pub sales_price_per_unit: f64,
    pub cost_of_production_per_unit: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CostOfProductionOutput {
    pub unit_profit_margin: f64,
    pub profit_margin_pct: f64,
}

pub struct CostOfProductionFormula;

impl Formula for CostOfProductionFormula {
    type Input = CostOfProductionInput;
    type Output = CostOfProductionOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "crop_cost_of_production_margin",
            category: "agriculture",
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
        senti_fee_validators::require_greater_than_zero(input.sales_price_per_unit, "sales_price_per_unit")?;
        senti_fee_validators::require_non_negative(input.cost_of_production_per_unit, "cost_of_production_per_unit")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let profit = input.sales_price_per_unit - input.cost_of_production_per_unit;
        let margin = (profit / input.sales_price_per_unit) * 100.0;

        Ok(CostOfProductionOutput {
            unit_profit_margin: (profit * 100.0).round() / 100.0,
            profit_margin_pct: (margin * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Cost-of-Production Margin evaluates crop profitability by comparing selling price relative to total variable production costs.",
            "ProfitMargin = (Price - Cost) / Price * 100",
            "Farm business management margin analysis"
        )
        .with_step("Margin %", "(Price - Cost) / Price * 100", format!("({} - {}) / {} * 100", input.sales_price_per_unit, input.cost_of_production_per_unit, input.sales_price_per_unit), format!("{}%", output.profit_margin_pct))
    }
}

// ────────────────────────────────────────────────────────
// 8. Land Lease Net Present Value (NPV)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LandLeaseNpvInput {
    pub annual_lease_payment: f64,
    pub lease_term_years: u32,
    pub discount_rate_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LandLeaseNpvOutput {
    pub lease_npv: f64,
}

pub struct LandLeaseNpvFormula;

impl Formula for LandLeaseNpvFormula {
    type Input = LandLeaseNpvInput;
    type Output = LandLeaseNpvOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "agricultural_land_lease_npv",
            category: "agriculture",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "number", "percent"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.annual_lease_payment, "annual_lease_payment")?;
        senti_fee_validators::require_greater_than_zero(input.discount_rate_pct, "discount_rate_pct")?;
        if input.lease_term_years == 0 {
            return Err(ValidationError::new("lease_term_years must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let r = input.discount_rate_pct / 100.0;
        let mut npv = 0.0_f64;
        
        for t in 1..=input.lease_term_years {
            npv += input.annual_lease_payment / (1.0 + r).powi(t as i32);
        }

        Ok(LandLeaseNpvOutput { lease_npv: (npv * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Land Lease Net Present Value determines present capital value of agricultural lease payments over time.",
            "NPV = Sum( LeasePayment / (1 + r)^t )",
            "Agricultural real estate valuation standard"
        )
        .with_step("Lease NPV", "Sum(Payment / (1 + r)^t)", format!("Payment: {}, Years: {}, Rate: {}%", input.annual_lease_payment, input.lease_term_years, input.discount_rate_pct), format!("{}", output.lease_npv))
    }
}

// ────────────────────────────────────────────────────────
// 9. Fertilizer/Input ROI
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InputRoiInput {
    pub yield_increase_per_acre: f64,
    pub crop_market_price: f64,
    pub input_cost_per_acre: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InputRoiOutput {
    pub net_incremental_revenue: f64,
    pub input_roi_pct: f64,
}

pub struct InputRoiFormula;

impl Formula for InputRoiFormula {
    type Input = InputRoiInput;
    type Output = InputRoiOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "agricultural_input_fertilizer_roi",
            category: "agriculture",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["number", "amount", "amount"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.input_cost_per_acre, "input_cost_per_acre")?;
        senti_fee_validators::require_non_negative(input.yield_increase_per_acre, "yield_increase_per_acre")?;
        senti_fee_validators::require_non_negative(input.crop_market_price, "crop_market_price")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let gross_inc_rev = input.yield_increase_per_acre * input.crop_market_price;
        let net_inc_rev = gross_inc_rev - input.input_cost_per_acre;
        let roi = (net_inc_rev / input.input_cost_per_acre) * 100.0;

        Ok(InputRoiOutput {
            net_incremental_revenue: (net_inc_rev * 100.0).round() / 100.0,
            input_roi_pct: (roi * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fertilizer / Input ROI evaluates profitability of incremental farm technology purchases.",
            "ROI = (IncrementalYield * CropPrice - InputCost) / InputCost * 100",
            "Agronomy economic yield standards"
        )
        .with_step("Input ROI %", "(RevenueIncrease - Cost) / Cost * 100", format!("({} * {} - {}) / {} * 100", input.yield_increase_per_acre, input.crop_market_price, input.input_cost_per_acre, input.input_cost_per_acre), format!("{}%", output.input_roi_pct))
    }
}

// ────────────────────────────────────────────────────────
// 10. Irrigation Payback Period
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IrrigationPaybackInput {
    pub installation_cost: f64,
    pub annual_water_savings_value: f64,
    pub annual_crop_yield_gain_value: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IrrigationPaybackOutput {
    pub total_annual_economic_benefit: f64,
    pub payback_period_years: f64,
}

pub struct IrrigationPaybackFormula;

impl Formula for IrrigationPaybackFormula {
    type Input = IrrigationPaybackInput;
    type Output = IrrigationPaybackOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "irrigation_capital_payback_period",
            category: "agriculture",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount"],
            output_unit: "years",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.installation_cost, "installation_cost")?;
        senti_fee_validators::require_non_negative(input.annual_water_savings_value, "annual_water_savings_value")?;
        senti_fee_validators::require_non_negative(input.annual_crop_yield_gain_value, "annual_crop_yield_gain_value")?;
        if input.annual_water_savings_value + input.annual_crop_yield_gain_value <= 0.0 {
            return Err(ValidationError::new("combined annual savings/yield gains must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let annual_benefit = input.annual_water_savings_value + input.annual_crop_yield_gain_value;
        let payback = input.installation_cost / annual_benefit;

        Ok(IrrigationPaybackOutput {
            total_annual_economic_benefit: (annual_benefit * 100.0).round() / 100.0,
            payback_period_years: (payback * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Irrigation Payback Period estimates the amortization term for farm irrigation capital investments.",
            "AnnualBenefit = WaterSavings + YieldGains; PaybackYears = Cost / AnnualBenefit",
            "Agricultural capitalization budgeting models"
        )
        .with_step("Payback Period (Years)", "Cost / Benefit", format!("{} / {}", input.installation_cost, output.total_annual_economic_benefit), format!("{}", output.payback_period_years))
    }
}

// ────────────────────────────────────────────────────────
// 11. Livestock Valuation
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LivestockValuationInput {
    pub average_weight_kg: f64,
    pub price_per_kg: f64,
    pub breed_premium_pct: f64, // e.g. 10% premium for pedigree
    pub head_count: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LivestockValuationOutput {
    pub average_value_per_head: f64,
    pub total_herd_valuation: f64,
}

pub struct LivestockValuationFormula;

impl Formula for LivestockValuationFormula {
    type Input = LivestockValuationInput;
    type Output = LivestockValuationOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "livestock_herd_valuation",
            category: "agriculture",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["number", "amount", "percent", "number"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.average_weight_kg, "average_weight_kg")?;
        senti_fee_validators::require_non_negative(input.price_per_kg, "price_per_kg")?;
        senti_fee_validators::require_non_negative(input.breed_premium_pct, "breed_premium_pct")?;
        if input.head_count == 0 {
            return Err(ValidationError::new("head_count must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let base_val = input.average_weight_kg * input.price_per_kg;
        let premium = base_val * (input.breed_premium_pct / 100.0);
        let val_per_head = base_val + premium;
        let total = val_per_head * (input.head_count as f64);

        Ok(LivestockValuationOutput {
            average_value_per_head: (val_per_head * 100.0).round() / 100.0,
            total_herd_valuation: (total * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Livestock Valuation calculates herd asset value using weight, base spot pricing, and pedigree premiums.",
            "ValPerHead = Weight * PricePerKg * (1 + BreedPremium); TotalValuation = ValPerHead * HeadCount",
            "Livestock industry appraisal standards"
        )
        .with_step("Herd Valuation", "ValPerHead * HeadCount", format!("{} * {}", output.average_value_per_head, input.head_count), format!("{}", output.total_herd_valuation))
    }
}

// ────────────────────────────────────────────────────────
// 12. Feed Conversion Ratio (FCR)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FeedConversionInput {
    pub total_feed_consumed_kg: f64,
    pub total_weight_gain_kg: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FeedConversionOutput {
    pub feed_conversion_ratio: f64, // lower is better/more efficient
}

pub struct FeedConversionFormula;

impl Formula for FeedConversionFormula {
    type Input = FeedConversionInput;
    type Output = FeedConversionOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "livestock_feed_conversion_ratio",
            category: "agriculture",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["number", "number"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.total_weight_gain_kg, "total_weight_gain_kg")?;
        senti_fee_validators::require_non_negative(input.total_feed_consumed_kg, "total_feed_consumed_kg")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let fcr = input.total_feed_consumed_kg / input.total_weight_gain_kg;
        Ok(FeedConversionOutput { feed_conversion_ratio: (fcr * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Feed Conversion Ratio (FCR) measures livestock feed efficiency by comparing total feed intake to body weight gain.",
            "FCR = FeedConsumed / WeightGain",
            "Animal husbandry production economics standards"
        )
        .with_step("FCR Ratio", "Feed / Gain", format!("{} / {}", input.total_feed_consumed_kg, input.total_weight_gain_kg), format!("{}", output.feed_conversion_ratio))
    }
}

// ────────────────────────────────────────────────────────
// 13. Crop Rotation Profitability Boost
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CropRotationInput {
    pub baseline_yield_per_acre: f64,
    pub rotation_yield_increase_pct: f64, // e.g. 15.0% boost from legume rotation
    pub crop_market_price: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CropRotationOutput {
    pub rotation_yield_per_acre: f64,
    pub incremental_revenue_per_acre: f64,
}

pub struct CropRotationFormula;

impl Formula for CropRotationFormula {
    type Input = CropRotationInput;
    type Output = CropRotationOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "crop_rotation_profitability_boost",
            category: "agriculture",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["number", "percent", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.baseline_yield_per_acre, "baseline_yield_per_acre")?;
        senti_fee_validators::require_non_negative(input.rotation_yield_increase_pct, "rotation_yield_increase_pct")?;
        senti_fee_validators::require_non_negative(input.crop_market_price, "crop_market_price")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let boost = 1.0 + (input.rotation_yield_increase_pct / 100.0);
        let rot_yield = input.baseline_yield_per_acre * boost;
        let inc_rev = (rot_yield - input.baseline_yield_per_acre) * input.crop_market_price;

        Ok(CropRotationOutput {
            rotation_yield_per_acre: (rot_yield * 100.0).round() / 100.0,
            incremental_revenue_per_acre: (inc_rev * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Crop Rotation Profitability Boost calculates yield improvements and financial gains of rotating crops.",
            "RotationYield = Baseline * (1 + BoostPct); IncrementalRevenue = (RotationYield - Baseline) * Price",
            "Sustainable agriculture economic standards"
        )
        .with_step("Incremental Revenue", "YieldIncrease * Price", format!("{} * {}", output.rotation_yield_per_acre - input.baseline_yield_per_acre, input.crop_market_price), format!("{}", output.incremental_revenue_per_acre))
    }
}

// ────────────────────────────────────────────────────────
// 14. Tractor Lease vs. Purchase Threshold
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FarmAssetLeaseVsBuyInput {
    pub purchase_price: f64,
    pub annual_maintenance_cost: f64,
    pub estimated_useful_life_years: u32,
    pub annual_lease_cost: f64,
    pub cost_of_capital_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FarmAssetLeaseVsBuyOutput {
    pub pv_of_purchase: f64,
    pub pv_of_lease: f64,
    pub cheaper_option: String,
}

pub struct FarmAssetLeaseVsBuyFormula;

impl Formula for FarmAssetLeaseVsBuyFormula {
    type Input = FarmAssetLeaseVsBuyInput;
    type Output = FarmAssetLeaseVsBuyOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "farm_asset_lease_vs_buy_comparison",
            category: "agriculture",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "number", "amount", "percent"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.purchase_price, "purchase_price")?;
        senti_fee_validators::require_greater_than_zero(input.estimated_useful_life_years as f64, "estimated_useful_life_years")?;
        senti_fee_validators::require_non_negative(input.annual_maintenance_cost, "annual_maintenance_cost")?;
        senti_fee_validators::require_non_negative(input.annual_lease_cost, "annual_lease_cost")?;
        senti_fee_validators::require_greater_than_zero(input.cost_of_capital_pct, "cost_of_capital_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let r = input.cost_of_capital_pct / 100.0;
        
        // PV of purchase = upfront + annual maintenance discounted
        let mut pv_buy = input.purchase_price;
        // PV of lease = annual lease discounted
        let mut pv_lease = 0.0_f64;

        for t in 1..=input.estimated_useful_life_years {
            let discount = (1.0 + r).powi(t as i32);
            pv_buy += input.annual_maintenance_cost / discount;
            pv_lease += input.annual_lease_cost / discount;
        }

        let cheaper = if pv_buy < pv_lease {
            "Purchase".to_string()
        } else {
            "Lease".to_string()
        };

        Ok(FarmAssetLeaseVsBuyOutput {
            pv_of_purchase: (pv_buy * 100.0).round() / 100.0,
            pv_of_lease: (pv_lease * 100.0).round() / 100.0,
            cheaper_option: cheaper,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Tractor/Farm Asset Lease vs. Purchase compares present value cost structures of equipment financing.",
            "PV_Buy = Upfront + Sum(Maintenance / (1+r)^t); PV_Lease = Sum(LeaseCost / (1+r)^t)",
            "Farm agricultural equipment budgeting analysis"
        )
        .with_step("PV of Purchasing", "Upfront + discounted maintenance", format!("Upfront: {}, Maintenance: {}, Rate: {}%", input.purchase_price, input.annual_maintenance_cost, input.cost_of_capital_pct), format!("{}", output.pv_of_purchase))
        .with_step("PV of Leasing", "Discounted lease payments", format!("LeaseCost: {}", input.annual_lease_cost), format!("{}", output.pv_of_lease))
    }
}

// ────────────────────────────────────────────────────────
// 15. Cooperative Profit Dividend Split
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CoopDividendInput {
    pub total_cooperative_distributable_surplus: f64,
    pub farmer_patronage_volume_amount: f64, // farmer's transactions with the coop
    pub total_coop_patronage_volume_amount: f64,
    pub retention_reserve_rate_pct: f64, // fraction kept for cooperative capital
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CoopDividendOutput {
    pub net_distributable_pool: f64,
    pub farmer_dividend_payout: f64,
}

pub struct CoopDividendFormula;

impl Formula for CoopDividendFormula {
    type Input = CoopDividendInput;
    type Output = CoopDividendOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "cooperative_patronage_dividend_split",
            category: "agriculture",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount", "percent"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.total_coop_patronage_volume_amount, "total_coop_patronage_volume_amount")?;
        senti_fee_validators::require_non_negative(input.total_cooperative_distributable_surplus, "total_cooperative_distributable_surplus")?;
        senti_fee_validators::require_non_negative(input.farmer_patronage_volume_amount, "farmer_patronage_volume_amount")?;
        if input.retention_reserve_rate_pct < 0.0 || input.retention_reserve_rate_pct > 100.0 {
            return Err(ValidationError::new("retention_reserve_rate_pct must be between 0.0 and 100.0"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let retention = input.total_cooperative_distributable_surplus * (input.retention_reserve_rate_pct / 100.0);
        let net_pool = input.total_cooperative_distributable_surplus - retention;
        
        let share = input.farmer_patronage_volume_amount / input.total_coop_patronage_volume_amount;
        let payout = net_pool * share;

        Ok(CoopDividendOutput {
            net_distributable_pool: (net_pool * 100.0).round() / 100.0,
            farmer_dividend_payout: (payout * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Cooperative Profit Dividend Split calculates patronage dividends distributed to member farmers based on transaction share.",
            "NetPool = DistributableSurplus * (1 - RetentionRate); Payout = NetPool * (FarmerVolume / TotalVolume)",
            "ICA Cooperative Principles and patron billing standards"
        )
        .with_step("Farmer Payout", "NetPool * VolumeShare", format!("{} * ({} / {})", output.net_distributable_pool, input.farmer_patronage_volume_amount, input.total_coop_patronage_volume_amount), format!("{}", output.farmer_dividend_payout))
    }
}

// ────────────────────────────────────────────────────────
// 16. Farm Asset Turnover
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FarmAssetTurnoverInput {
    pub gross_revenue: f64,
    pub total_farm_assets: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FarmAssetTurnoverOutput {
    pub turnover_ratio: f64,
}

pub struct FarmAssetTurnoverFormula;

impl Formula for FarmAssetTurnoverFormula {
    type Input = FarmAssetTurnoverInput;
    type Output = FarmAssetTurnoverOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "farm_asset_turnover",
            category: "agriculture",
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
        senti_fee_validators::require_non_negative(input.gross_revenue, "gross_revenue")?;
        senti_fee_validators::require_greater_than_zero(input.total_farm_assets, "total_farm_assets")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let val = input.gross_revenue / input.total_farm_assets;
        Ok(FarmAssetTurnoverOutput { turnover_ratio: (val * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Farm Asset Turnover evaluates the efficiency of farm asset utilization to generate revenue.",
            "Turnover Ratio = Gross Revenue / Total Farm Assets",
            "Agricultural financial efficiency guidelines"
        )
        .with_step("Turnover Ratio", "Revenue / Assets", format!("{} / {}", input.gross_revenue, input.total_farm_assets), format!("{}", output.turnover_ratio))
    }
}

// ────────────────────────────────────────────────────────
// 17. Soil Organic Matter ROI
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SoilOrganicMatterRoiInput {
    pub current_som_pct: f64,
    pub target_som_pct: f64,
    pub yield_increase_per_som_pct_value: f64,
    pub improvement_cost_per_acre: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SoilOrganicMatterRoiOutput {
    pub estimated_yield_increase_value: f64,
    pub net_roi_pct: f64,
}

pub struct SoilOrganicMatterRoiFormula;

impl Formula for SoilOrganicMatterRoiFormula {
    type Input = SoilOrganicMatterRoiInput;
    type Output = SoilOrganicMatterRoiOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "soil_organic_matter_roi",
            category: "agriculture",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percentage", "percentage", "amount", "amount"],
            output_unit: "percentage",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.current_som_pct, "current_som_pct")?;
        senti_fee_validators::require_non_negative(input.target_som_pct, "target_som_pct")?;
        senti_fee_validators::require_non_negative(input.yield_increase_per_som_pct_value, "yield_increase_per_som_pct_value")?;
        senti_fee_validators::require_greater_than_zero(input.improvement_cost_per_acre, "improvement_cost_per_acre")?;
        if input.target_som_pct < input.current_som_pct {
            return Err(ValidationError::new("Target SOM% cannot be less than current SOM%"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let diff = input.target_som_pct - input.current_som_pct;
        let inc_val = diff * input.yield_increase_per_som_pct_value;
        let roi = ((inc_val - input.improvement_cost_per_acre) / input.improvement_cost_per_acre) * 100.0;
        Ok(SoilOrganicMatterRoiOutput {
            estimated_yield_increase_value: (inc_val * 100.0).round() / 100.0,
            net_roi_pct: (roi * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Soil Organic Matter ROI estimates profitability of investing in soil quality improvements based on yield boost.",
            "YieldIncreaseValue = (TargetSOM - CurrentSOM) * BoostValuePerSOM; NetRoi% = (YieldIncreaseValue - Cost) / Cost * 100",
            "Soil science and agronomic economic analysis"
        )
        .with_step("ROI%", "(Increase - Cost) / Cost * 100", format!("({} - {}) / {} * 100", output.estimated_yield_increase_value, input.improvement_cost_per_acre, input.improvement_cost_per_acre), format!("{}%", output.net_roi_pct))
    }
}

// ────────────────────────────────────────────────────────
// 18. Water Use Efficiency
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WaterUseEfficiencyInput {
    pub total_yield_amount: f64,
    pub irrigation_water_volume_m3: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WaterUseEfficiencyOutput {
    pub efficiency_kg_per_m3: f64,
}

pub struct WaterUseEfficiencyFormula;

impl Formula for WaterUseEfficiencyFormula {
    type Input = WaterUseEfficiencyInput;
    type Output = WaterUseEfficiencyOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "water_use_efficiency",
            category: "agriculture",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["kg", "m3"],
            output_unit: "kg_per_m3",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.total_yield_amount, "total_yield_amount")?;
        senti_fee_validators::require_greater_than_zero(input.irrigation_water_volume_m3, "irrigation_water_volume_m3")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let eff = input.total_yield_amount / input.irrigation_water_volume_m3;
        Ok(WaterUseEfficiencyOutput { efficiency_kg_per_m3: (eff * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Water Use Efficiency measures the crop yield produced per cubic meter of irrigation water applied.",
            "Water Use Efficiency = Total Yield / Irrigation Water Volume",
            "Sustainable agriculture standards"
        )
        .with_step("Efficiency", "Yield / Volume", format!("{} / {}", input.total_yield_amount, input.irrigation_water_volume_m3), format!("{}", output.efficiency_kg_per_m3))
    }
}

// ────────────────────────────────────────────────────────
// 19. Crop Harvest Loss
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CropHarvestLossInput {
    pub total_potential_yield: f64,
    pub actual_harvested_yield: f64,
    pub crop_market_price_per_unit: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CropHarvestLossOutput {
    pub loss_amount: f64,
    pub loss_value_usd: f64,
}

pub struct CropHarvestLossFormula;

impl Formula for CropHarvestLossFormula {
    type Input = CropHarvestLossInput;
    type Output = CropHarvestLossOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "crop_harvest_loss",
            category: "agriculture",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["units", "units", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.total_potential_yield, "total_potential_yield")?;
        senti_fee_validators::require_non_negative(input.actual_harvested_yield, "actual_harvested_yield")?;
        senti_fee_validators::require_non_negative(input.crop_market_price_per_unit, "crop_market_price_per_unit")?;
        if input.total_potential_yield < input.actual_harvested_yield {
            return Err(ValidationError::new("Total potential yield cannot be less than actual harvested yield"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let loss = input.total_potential_yield - input.actual_harvested_yield;
        let val = loss * input.crop_market_price_per_unit;
        Ok(CropHarvestLossOutput {
            loss_amount: (loss * 100.0).round() / 100.0,
            loss_value_usd: (val * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Crop Harvest Loss quantifies the yield and financial loss during crop harvesting operations.",
            "LossAmount = PotentialYield - HarvestedYield; LossValue = LossAmount * MarketPrice",
            "Agricultural operations standards"
        )
        .with_step("Loss Value", "Loss * Price", format!("{} * {}", output.loss_amount, input.crop_market_price_per_unit), format!("{}", output.loss_value_usd))
    }
}

// ────────────────────────────────────────────────────────
// 20. Livestock Mortality Risk
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LivestockMortalityRiskInput {
    pub herd_size: f64,
    pub expected_mortality_rate_pct: f64,
    pub replacement_cost_per_head: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LivestockMortalityRiskOutput {
    pub estimated_loss_head: f64,
    pub financial_risk_exposure: f64,
}

pub struct LivestockMortalityRiskFormula;

impl Formula for LivestockMortalityRiskFormula {
    type Input = LivestockMortalityRiskInput;
    type Output = LivestockMortalityRiskOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "livestock_mortality_risk",
            category: "agriculture",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["head", "percentage", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.herd_size, "herd_size")?;
        senti_fee_validators::require_range(input.expected_mortality_rate_pct, 0.0, 100.0, "expected_mortality_rate_pct")?;
        senti_fee_validators::require_non_negative(input.replacement_cost_per_head, "replacement_cost_per_head")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let loss = input.herd_size * (input.expected_mortality_rate_pct / 100.0);
        let exposure = loss * input.replacement_cost_per_head;
        Ok(LivestockMortalityRiskOutput {
            estimated_loss_head: (loss * 100.0).round() / 100.0,
            financial_risk_exposure: (exposure * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Livestock Mortality Risk estimates the expected loss in head counts and replacement costs.",
            "ExpectedLossHead = HerdSize * (MortalityRate% / 100); RiskExposure = ExpectedLossHead * ReplacementCost",
            "Livestock actuarial standards"
        )
        .with_step("Risk Exposure", "Loss * Replacement Cost", format!("{} * {}", output.estimated_loss_head, input.replacement_cost_per_head), format!("{}", output.financial_risk_exposure))
    }
}

// ────────────────────────────────────────────────────────
// 21. Livestock Average Daily Gain (ADG)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LivestockAverageDailyGainInput {
    pub initial_weight_kg: f64,
    pub final_weight_kg: f64,
    pub feeding_days: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LivestockAverageDailyGainOutput {
    pub average_daily_gain_kg: f64,
}

pub struct LivestockAverageDailyGainFormula;

impl Formula for LivestockAverageDailyGainFormula {
    type Input = LivestockAverageDailyGainInput;
    type Output = LivestockAverageDailyGainOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "livestock_average_daily_gain",
            category: "agriculture",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["kg", "kg", "days"],
            output_unit: "kg_per_day",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.initial_weight_kg, "initial_weight_kg")?;
        senti_fee_validators::require_non_negative(input.final_weight_kg, "final_weight_kg")?;
        senti_fee_validators::require_greater_than_zero(input.feeding_days, "feeding_days")?;
        if input.final_weight_kg < input.initial_weight_kg {
            return Err(ValidationError::new("Final weight cannot be less than initial weight"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let adg = (input.final_weight_kg - input.initial_weight_kg) / input.feeding_days;
        Ok(LivestockAverageDailyGainOutput { average_daily_gain_kg: (adg * 1000.0).round() / 1000.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Livestock Average Daily Gain (ADG) measures the rate of weight gain per day during a feeding period.",
            "ADG = (Final Weight - Initial Weight) / Feeding Days",
            "Livestock productivity benchmarks"
        )
        .with_step("ADG", "(Final - Initial) / Days", format!("({} - {}) / {}", input.final_weight_kg, input.initial_weight_kg, input.feeding_days), format!("{}", output.average_daily_gain_kg))
    }
}

// ────────────────────────────────────────────────────────
// 22. Farm Gross Margin
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FarmGrossMarginInput {
    pub yield_per_acre: f64,
    pub price_per_unit: f64,
    pub variable_costs_per_acre: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FarmGrossMarginOutput {
    pub gross_margin_per_acre: f64,
}

pub struct FarmGrossMarginFormula;

impl Formula for FarmGrossMarginFormula {
    type Input = FarmGrossMarginInput;
    type Output = FarmGrossMarginOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "farm_gross_margin",
            category: "agriculture",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["units", "amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.yield_per_acre, "yield_per_acre")?;
        senti_fee_validators::require_non_negative(input.price_per_unit, "price_per_unit")?;
        senti_fee_validators::require_non_negative(input.variable_costs_per_acre, "variable_costs_per_acre")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let margin = (input.yield_per_acre * input.price_per_unit) - input.variable_costs_per_acre;
        Ok(FarmGrossMarginOutput { gross_margin_per_acre: (margin * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Farm Gross Margin calculates the gross profit margin generated per acre of crop cultivation.",
            "Gross Margin per Acre = (Yield per Acre * Price) - Variable Costs",
            "Farm management accounting standards"
        )
        .with_step("Gross Margin per Acre", "(Yield * Price) - Variable Costs", format!("({} * {}) - {}", input.yield_per_acre, input.price_per_unit, input.variable_costs_per_acre), format!("{}", output.gross_margin_per_acre))
    }
}

// ────────────────────────────────────────────────────────
// 23. Silage Dry Matter Cost
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SilageDryMatterCostInput {
    pub as_fed_price_per_ton: f64,
    pub dry_matter_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SilageDryMatterCostOutput {
    pub dry_matter_price_per_ton: f64,
}

pub struct SilageDryMatterCostFormula;

impl Formula for SilageDryMatterCostFormula {
    type Input = SilageDryMatterCostInput;
    type Output = SilageDryMatterCostOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "silage_dry_matter_cost",
            category: "agriculture",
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
        senti_fee_validators::require_non_negative(input.as_fed_price_per_ton, "as_fed_price_per_ton")?;
        senti_fee_validators::require_range(input.dry_matter_pct, 1.0, 100.0, "dry_matter_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let cost = input.as_fed_price_per_ton / (input.dry_matter_pct / 100.0);
        Ok(SilageDryMatterCostOutput { dry_matter_price_per_ton: (cost * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Silage Dry Matter Cost calculates the actual nutrient cost of feed by removing moisture content.",
            "Dry Matter Cost per Ton = As-Fed Price / (Dry Matter% / 100)",
            "Feed and animal nutrition economics"
        )
        .with_step("Dry Matter Cost", "As-Fed Price / Dry Matter Ratio", format!("{} / {}", input.as_fed_price_per_ton, input.dry_matter_pct / 100.0), format!("{}", output.dry_matter_price_per_ton))
    }
}

// ────────────────────────────────────────────────────────
// 24. Agricultural Carbon Sequestration Credit
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgriCarbonSequestrationCreditInput {
    pub acreage: f64,
    pub tons_co2_sequestered_per_acre_year: f64,
    pub carbon_credit_price_per_ton: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgriCarbonSequestrationCreditOutput {
    pub total_co2_sequestered_tons: f64,
    pub total_credit_value: f64,
}

pub struct AgriCarbonSequestrationCreditFormula;

impl Formula for AgriCarbonSequestrationCreditFormula {
    type Input = AgriCarbonSequestrationCreditInput;
    type Output = AgriCarbonSequestrationCreditOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "agri_carbon_sequestration_credit",
            category: "agriculture",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["acres", "tons", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.acreage, "acreage")?;
        senti_fee_validators::require_non_negative(input.tons_co2_sequestered_per_acre_year, "tons_co2_sequestered_per_acre_year")?;
        senti_fee_validators::require_non_negative(input.carbon_credit_price_per_ton, "carbon_credit_price_per_ton")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let co2 = input.acreage * input.tons_co2_sequestered_per_acre_year;
        let value = co2 * input.carbon_credit_price_per_ton;
        Ok(AgriCarbonSequestrationCreditOutput {
            total_co2_sequestered_tons: (co2 * 100.0).round() / 100.0,
            total_credit_value: (value * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Agricultural Carbon Sequestration Credit calculates potential offset value from farm carbon retention.",
            "TotalCO2 = Acreage * SequesteredRate; CreditValue = TotalCO2 * CreditPrice",
            "ESG and carbon offset methodologies"
        )
        .with_step("Total Credit Value", "CO2 * Price", format!("{} * {}", output.total_co2_sequestered_tons, input.carbon_credit_price_per_ton), format!("{}", output.total_credit_value))
    }
}

// ────────────────────────────────────────────────────────
// 25. Farrowing Index
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FarrowingIndexInput {
    pub litters_per_sow_year: f64,
    pub average_piglets_weaned_per_litter: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FarrowingIndexOutput {
    pub weaned_pigs_per_sow_year: f64,
}

pub struct FarrowingIndexFormula;

impl Formula for FarrowingIndexFormula {
    type Input = FarrowingIndexInput;
    type Output = FarrowingIndexOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "farrowing_index",
            category: "agriculture",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["number", "number"],
            output_unit: "number",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.litters_per_sow_year, "litters_per_sow_year")?;
        senti_fee_validators::require_non_negative(input.average_piglets_weaned_per_litter, "average_piglets_weaned_per_litter")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let index = input.litters_per_sow_year * input.average_piglets_weaned_per_litter;
        Ok(FarrowingIndexOutput { weaned_pigs_per_sow_year: (index * 10.0).round() / 10.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Farrowing Index measures pig production efficiency per sow per year.",
            "Weaned Pigs per Sow per Year = Litters per Year * Weaned Piglets per Litter",
            "Swine production benchmarking"
        )
        .with_step("Weaned pigs per sow year", "Litters * Piglets", format!("{} * {}", input.litters_per_sow_year, input.average_piglets_weaned_per_litter), format!("{}", output.weaned_pigs_per_sow_year))
    }
}

// ────────────────────────────────────────────────────────
// 26. Milk Yield Profitability
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MilkYieldProfitabilityInput {
    pub daily_milk_yield_liters: f64,
    pub milk_price_per_liter: f64,
    pub daily_feed_cost_per_cow: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MilkYieldProfitabilityOutput {
    pub margin_over_feed_cost: f64,
}

pub struct MilkYieldProfitabilityFormula;

impl Formula for MilkYieldProfitabilityFormula {
    type Input = MilkYieldProfitabilityInput;
    type Output = MilkYieldProfitabilityOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "milk_yield_profitability",
            category: "agriculture",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["liters", "amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.daily_milk_yield_liters, "daily_milk_yield_liters")?;
        senti_fee_validators::require_non_negative(input.milk_price_per_liter, "milk_price_per_liter")?;
        senti_fee_validators::require_non_negative(input.daily_feed_cost_per_cow, "daily_feed_cost_per_cow")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let margin = (input.daily_milk_yield_liters * input.milk_price_per_liter) - input.daily_feed_cost_per_cow;
        Ok(MilkYieldProfitabilityOutput { margin_over_feed_cost: (margin * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Milk Yield Profitability evaluates the margin over feed cost (MOFC) per cow per day.",
            "Margin Over Feed Cost = (Daily Yield * Milk Price) - Daily Feed Cost",
            "Dairy herd economic metrics"
        )
        .with_step("Margin Over Feed Cost", "(Yield * Price) - Feed Cost", format!("({} * {}) - {}", input.daily_milk_yield_liters, input.milk_price_per_liter, input.daily_feed_cost_per_cow), format!("{}", output.margin_over_feed_cost))
    }
}

// ────────────────────────────────────────────────────────
// 27. Poultry Feed Efficiency
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PoultryFeedEfficiencyInput {
    pub total_feed_consumed_kg: f64,
    pub total_weight_gain_kg: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PoultryFeedEfficiencyOutput {
    pub feed_conversion_ratio: f64,
}

pub struct PoultryFeedEfficiencyFormula;

impl Formula for PoultryFeedEfficiencyFormula {
    type Input = PoultryFeedEfficiencyInput;
    type Output = PoultryFeedEfficiencyOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "poultry_feed_efficiency",
            category: "agriculture",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["kg", "kg"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.total_feed_consumed_kg, "total_feed_consumed_kg")?;
        senti_fee_validators::require_greater_than_zero(input.total_weight_gain_kg, "total_weight_gain_kg")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let fcr = input.total_feed_consumed_kg / input.total_weight_gain_kg;
        Ok(PoultryFeedEfficiencyOutput { feed_conversion_ratio: (fcr * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Poultry Feed Efficiency determines the Feed Conversion Ratio (FCR) for a poultry flock.",
            "FCR = Total Feed Consumed / Total Weight Gain",
            "Poultry management standards"
        )
        .with_step("FCR", "Feed Consumed / Weight Gain", format!("{} / {}", input.total_feed_consumed_kg, input.total_weight_gain_kg), format!("{}", output.feed_conversion_ratio))
    }
}

// ────────────────────────────────────────────────────────
// 28. Farm Debt Coverage Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FarmDebtCoverageRatioInput {
    pub net_farm_income: f64,
    pub interest_paid: f64,
    pub total_debt_service: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FarmDebtCoverageRatioOutput {
    pub dscr: f64,
}

pub struct FarmDebtCoverageRatioFormula;

impl Formula for FarmDebtCoverageRatioFormula {
    type Input = FarmDebtCoverageRatioInput;
    type Output = FarmDebtCoverageRatioOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "farm_debt_coverage_ratio",
            category: "agriculture",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.net_farm_income, "net_farm_income")?;
        senti_fee_validators::require_non_negative(input.interest_paid, "interest_paid")?;
        senti_fee_validators::require_greater_than_zero(input.total_debt_service, "total_debt_service")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let coverage = (input.net_farm_income + input.interest_paid) / input.total_debt_service;
        Ok(FarmDebtCoverageRatioOutput { dscr: (coverage * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Farm Debt Coverage Ratio measures capability of farm operational income to service total debt liabilities.",
            "Debt Coverage Ratio = (Net Farm Income + Interest Paid) / Total Debt Service",
            "Agricultural lending standards"
        )
        .with_step("DSCR", "(Net Income + Interest) / Debt Service", format!("({} + {}) / {}", input.net_farm_income, input.interest_paid, input.total_debt_service), format!("{}", output.dscr))
    }
}

// ────────────────────────────────────────────────────────
// 29. Land Rent Cap Rate
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LandRentCapRateInput {
    pub annual_rent_per_acre: f64,
    pub land_value_per_acre: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LandRentCapRateOutput {
    pub cap_rate_pct: f64,
}

pub struct LandRentCapRateFormula;

impl Formula for LandRentCapRateFormula {
    type Input = LandRentCapRateInput;
    type Output = LandRentCapRateOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "land_rent_cap_rate",
            category: "agriculture",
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
        senti_fee_validators::require_non_negative(input.annual_rent_per_acre, "annual_rent_per_acre")?;
        senti_fee_validators::require_greater_than_zero(input.land_value_per_acre, "land_value_per_acre")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let rate = (input.annual_rent_per_acre / input.land_value_per_acre) * 100.0;
        Ok(LandRentCapRateOutput { cap_rate_pct: (rate * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Land Rent Cap Rate estimates return on farmland assets from rental cash yields.",
            "Cap Rate % = (Annual Rent / Land Value) * 100",
            "farmland investment standards"
        )
        .with_step("Cap Rate %", "Rent / Value * 100", format!("{} / {} * 100", input.annual_rent_per_acre, input.land_value_per_acre), format!("{}%", output.cap_rate_pct))
    }
}

// ────────────────────────────────────────────────────────
// 30. Farm Operating Expense Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FarmOperatingExpenseRatioInput {
    pub total_operating_expenses: f64,
    pub gross_farm_revenue: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FarmOperatingExpenseRatioOutput {
    pub operating_expense_ratio_pct: f64,
}

pub struct FarmOperatingExpenseRatioFormula;

impl Formula for FarmOperatingExpenseRatioFormula {
    type Input = FarmOperatingExpenseRatioInput;
    type Output = FarmOperatingExpenseRatioOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "farm_operating_expense_ratio",
            category: "agriculture",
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
        senti_fee_validators::require_non_negative(input.total_operating_expenses, "total_operating_expenses")?;
        senti_fee_validators::require_greater_than_zero(input.gross_farm_revenue, "gross_farm_revenue")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ratio = (input.total_operating_expenses / input.gross_farm_revenue) * 100.0;
        Ok(FarmOperatingExpenseRatioOutput { operating_expense_ratio_pct: (ratio * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Farm Operating Expense Ratio measures percentage of gross farm revenue used to cover operating expenses.",
            "Operating Expense Ratio % = (Operating Expenses / Gross Revenue) * 100",
            "Farm financial health indicators"
        )
        .with_step("OER %", "Expenses / Revenue * 100", format!("{} / {} * 100", input.total_operating_expenses, input.gross_farm_revenue), format!("{}%", output.operating_expense_ratio_pct))
    }
}

// ────────────────────────────────────────────────────────
// 31. Grain Drying Cost
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GrainDryingCostInput {
    pub initial_moisture_pct: f64,
    pub target_moisture_pct: f64,
    pub energy_cost_per_moisture_point_ton: f64,
    pub grain_weight_tons: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GrainDryingCostOutput {
    pub moisture_points_removed: f64,
    pub total_drying_cost: f64,
}

pub struct GrainDryingCostFormula;

impl Formula for GrainDryingCostFormula {
    type Input = GrainDryingCostInput;
    type Output = GrainDryingCostOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "grain_drying_cost",
            category: "agriculture",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percentage", "percentage", "amount", "tons"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_range(input.initial_moisture_pct, 0.0, 100.0, "initial_moisture_pct")?;
        senti_fee_validators::require_range(input.target_moisture_pct, 0.0, 100.0, "target_moisture_pct")?;
        senti_fee_validators::require_non_negative(input.energy_cost_per_moisture_point_ton, "energy_cost_per_moisture_point_ton")?;
        senti_fee_validators::require_non_negative(input.grain_weight_tons, "grain_weight_tons")?;
        if input.initial_moisture_pct < input.target_moisture_pct {
            return Err(ValidationError::new("Initial moisture cannot be less than target moisture"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let points = input.initial_moisture_pct - input.target_moisture_pct;
        let cost = points * input.energy_cost_per_moisture_point_ton * input.grain_weight_tons;
        Ok(GrainDryingCostOutput {
            moisture_points_removed: (points * 100.0).round() / 100.0,
            total_drying_cost: (cost * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Grain Drying Cost calculates expenses incurred to dry grain crops to safe storage moisture levels.",
            "MoisturePointsRemoved = Initial - Target; TotalDryingCost = Points * CostPerPointTon * Weight",
            "Grain processing post-harvest standards"
        )
        .with_step("Total Cost", "Points * UnitCost * Weight", format!("{} * {} * {}", output.moisture_points_removed, input.energy_cost_per_moisture_point_ton, input.grain_weight_tons), format!("{}", output.total_drying_cost))
    }
}

// ────────────────────────────────────────────────────────
// 32. Fertilizer Application Cost
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FertilizerApplicationCostInput {
    pub nitrogen_lbs_per_acre: f64,
    pub phosphorus_lbs_per_acre: f64,
    pub potassium_lbs_per_acre: f64,
    pub price_per_lb_n: f64,
    pub price_per_lb_p: f64,
    pub price_per_lb_k: f64,
    pub application_labor_cost_per_acre: f64,
    pub total_acres: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FertilizerApplicationCostOutput {
    pub fertilizer_cost_per_acre: f64,
    pub total_cost: f64,
}

pub struct FertilizerApplicationCostFormula;

impl Formula for FertilizerApplicationCostFormula {
    type Input = FertilizerApplicationCostInput;
    type Output = FertilizerApplicationCostOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fertilizer_application_cost",
            category: "agriculture",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["lbs", "lbs", "lbs", "amount", "amount", "amount", "amount", "acres"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.nitrogen_lbs_per_acre, "nitrogen_lbs_per_acre")?;
        senti_fee_validators::require_non_negative(input.phosphorus_lbs_per_acre, "phosphorus_lbs_per_acre")?;
        senti_fee_validators::require_non_negative(input.potassium_lbs_per_acre, "potassium_lbs_per_acre")?;
        senti_fee_validators::require_non_negative(input.price_per_lb_n, "price_per_lb_n")?;
        senti_fee_validators::require_non_negative(input.price_per_lb_p, "price_per_lb_p")?;
        senti_fee_validators::require_non_negative(input.price_per_lb_k, "price_per_lb_k")?;
        senti_fee_validators::require_non_negative(input.application_labor_cost_per_acre, "application_labor_cost_per_acre")?;
        senti_fee_validators::require_non_negative(input.total_acres, "total_acres")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let fert_cost = (input.nitrogen_lbs_per_acre * input.price_per_lb_n)
            + (input.phosphorus_lbs_per_acre * input.price_per_lb_p)
            + (input.potassium_lbs_per_acre * input.price_per_lb_k);
        let per_acre = fert_cost + input.application_labor_cost_per_acre;
        let total = per_acre * input.total_acres;
        Ok(FertilizerApplicationCostOutput {
            fertilizer_cost_per_acre: (per_acre * 100.0).round() / 100.0,
            total_cost: (total * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fertilizer Application Cost estimates the total input purchase and application cost for nutrient management.",
            "FertilizerCostPerAcre = (N_lbs * N_price) + (P_lbs * P_price) + (K_lbs * K_price) + LaborCost; Total = CostPerAcre * Acres",
            "Agronomic crop budgeting standards"
        )
        .with_step("Total Cost", "PerAcre * Acres", format!("{} * {}", output.fertilizer_cost_per_acre, input.total_acres), format!("{}", output.total_cost))
    }
}

// ────────────────────────────────────────────────────────
// 33. Pest Control Cost Benefit
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PestControlCostBenefitInput {
    pub untreated_yield_loss_pct: f64,
    pub expected_yield_per_acre: f64,
    pub crop_market_price: f64,
    pub pest_treatment_cost_per_acre: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PestControlCostBenefitOutput {
    pub saved_revenue_per_acre: f64,
    pub net_benefit_per_acre: f64,
}

pub struct PestControlCostBenefitFormula;

impl Formula for PestControlCostBenefitFormula {
    type Input = PestControlCostBenefitInput;
    type Output = PestControlCostBenefitOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pest_control_cost_benefit",
            category: "agriculture",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percentage", "units", "amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_range(input.untreated_yield_loss_pct, 0.0, 100.0, "untreated_yield_loss_pct")?;
        senti_fee_validators::require_non_negative(input.expected_yield_per_acre, "expected_yield_per_acre")?;
        senti_fee_validators::require_non_negative(input.crop_market_price, "crop_market_price")?;
        senti_fee_validators::require_non_negative(input.pest_treatment_cost_per_acre, "pest_treatment_cost_per_acre")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let saved_rev = input.expected_yield_per_acre * (input.untreated_yield_loss_pct / 100.0) * input.crop_market_price;
        let net = saved_rev - input.pest_treatment_cost_per_acre;
        Ok(PestControlCostBenefitOutput {
            saved_revenue_per_acre: (saved_rev * 100.0).round() / 100.0,
            net_benefit_per_acre: (net * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pest Control Cost Benefit evaluates the financial viability of pest treatment options.",
            "SavedRevenue = ExpectedYield * LossRate * Price; NetBenefit = SavedRevenue - TreatmentCost",
            "Integrated Pest Management economic guidelines"
        )
        .with_step("Net Benefit per Acre", "SavedRevenue - Cost", format!("{} - {}", output.saved_revenue_per_acre, input.pest_treatment_cost_per_acre), format!("{}", output.net_benefit_per_acre))
    }
}

// ────────────────────────────────────────────────────────
// 34. Greenhouse Energy Cost
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GreenhouseEnergyCostInput {
    pub outside_temp_c: f64,
    pub inside_target_temp_c: f64,
    pub energy_required_coefficient_kw_c: f64,
    pub electricity_cost_per_kwh: f64,
    pub greenhouse_area_sqm: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GreenhouseEnergyCostOutput {
    pub hourly_heating_cost: f64,
}

pub struct GreenhouseEnergyCostFormula;

impl Formula for GreenhouseEnergyCostFormula {
    type Input = GreenhouseEnergyCostInput;
    type Output = GreenhouseEnergyCostOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "greenhouse_energy_cost",
            category: "agriculture",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["celsius", "celsius", "coefficient", "amount", "sqm"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.energy_required_coefficient_kw_c, "energy_required_coefficient_kw_c")?;
        senti_fee_validators::require_non_negative(input.electricity_cost_per_kwh, "electricity_cost_per_kwh")?;
        senti_fee_validators::require_greater_than_zero(input.greenhouse_area_sqm, "greenhouse_area_sqm")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let temp_delta = (input.inside_target_temp_c - input.outside_temp_c).max(0.0);
        let hourly = temp_delta * input.energy_required_coefficient_kw_c * input.electricity_cost_per_kwh * input.greenhouse_area_sqm;
        Ok(GreenhouseEnergyCostOutput { hourly_heating_cost: (hourly * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Greenhouse Energy Cost computes hourly heating costs based on climate temperature differentials.",
            "HourlyCost = Max(0, TargetTemp - OutsideTemp) * HeatCoeff * PowerPrice * Area",
            "Greenhouse environmental control economics"
        )
        .with_step("Hourly Heating Cost", "TempDelta * Coeff * Price * Area", format!("{} * {} * {} * {}",
            (input.inside_target_temp_c - input.outside_temp_c).max(0.0), input.energy_required_coefficient_kw_c, input.electricity_cost_per_kwh, input.greenhouse_area_sqm), format!("{}", output.hourly_heating_cost))
    }
}

// ────────────────────────────────────────────────────────
// 35. Farm Labor Productivity
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FarmLaborProductivityInput {
    pub total_yield_quantity: f64,
    pub price_per_unit: f64,
    pub total_labor_hours: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FarmLaborProductivityOutput {
    pub revenue_per_labor_hour: f64,
}

pub struct FarmLaborProductivityFormula;

impl Formula for FarmLaborProductivityFormula {
    type Input = FarmLaborProductivityInput;
    type Output = FarmLaborProductivityOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "farm_labor_productivity",
            category: "agriculture",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["units", "amount", "hours"],
            output_unit: "amount_per_hour",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.total_yield_quantity, "total_yield_quantity")?;
        senti_fee_validators::require_non_negative(input.price_per_unit, "price_per_unit")?;
        senti_fee_validators::require_greater_than_zero(input.total_labor_hours, "total_labor_hours")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let rev = (input.total_yield_quantity * input.price_per_unit) / input.total_labor_hours;
        Ok(FarmLaborProductivityOutput { revenue_per_labor_hour: (rev * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Farm Labor Productivity calculates gross farming revenue generated per worker labor hour.",
            "Revenue per Labor Hour = (Total Yield * Price) / Labor Hours",
            "Agricultural productivity standards"
        )
        .with_step("Revenue per Hour", "(Yield * Price) / Hours", format!("({} * {}) / {}", input.total_yield_quantity, input.price_per_unit, input.total_labor_hours), format!("{}", output.revenue_per_labor_hour))
    }
}

// ────────────────────────────────────────────────────────
// 36. Agricultural Machinery Depreciation
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgriMachineryDepreciationInput {
    pub purchase_price: f64,
    pub estimated_useful_hours: f64,
    pub hours_used_this_period: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgriMachineryDepreciationOutput {
    pub depreciation_amount: f64,
}

pub struct AgriMachineryDepreciationFormula;

impl Formula for AgriMachineryDepreciationFormula {
    type Input = AgriMachineryDepreciationInput;
    type Output = AgriMachineryDepreciationOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "agri_machinery_depreciation",
            category: "agriculture",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "hours", "hours"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.purchase_price, "purchase_price")?;
        senti_fee_validators::require_greater_than_zero(input.estimated_useful_hours, "estimated_useful_hours")?;
        senti_fee_validators::require_non_negative(input.hours_used_this_period, "hours_used_this_period")?;
        if input.hours_used_this_period > input.estimated_useful_hours {
            return Err(ValidationError::new("Hours used this period cannot exceed estimated useful hours"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let dep = input.purchase_price * (input.hours_used_this_period / input.estimated_useful_hours);
        Ok(AgriMachineryDepreciationOutput { depreciation_amount: (dep * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Agricultural Machinery Depreciation estimates asset value decay based on hours of operation.",
            "Depreciation Amount = Purchase Price * (Period Hours / Useful Hours)",
            "Farm equipment accounting guidelines"
        )
        .with_step("Depreciation", "Price * (Period Hours / Useful Hours)", format!("{} * ({} / {})", input.purchase_price, input.hours_used_this_period, input.estimated_useful_hours), format!("{}", output.depreciation_amount))
    }
}

// ────────────────────────────────────────────────────────
// 37. Farm Net Worth
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FarmNetWorthInput {
    pub total_farm_assets: f64,
    pub total_farm_liabilities: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FarmNetWorthOutput {
    pub net_worth: f64,
}

pub struct FarmNetWorthFormula;

impl Formula for FarmNetWorthFormula {
    type Input = FarmNetWorthInput;
    type Output = FarmNetWorthOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "farm_net_worth",
            category: "agriculture",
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
        senti_fee_validators::require_non_negative(input.total_farm_assets, "total_farm_assets")?;
        senti_fee_validators::require_non_negative(input.total_farm_liabilities, "total_farm_liabilities")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let net = input.total_farm_assets - input.total_farm_liabilities;
        Ok(FarmNetWorthOutput { net_worth: (net * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Farm Net Worth measures the equity structure of farm ownership.",
            "Net Worth = Total Assets - Total Liabilities",
            "farmland balance sheet standards"
        )
        .with_step("Net Worth", "Assets - Liabilities", format!("{} - {}", input.total_farm_assets, input.total_farm_liabilities), format!("{}", output.net_worth))
    }
}

// ────────────────────────────────────────────────────────
// 38. Crop Acreage Productivity
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CropAcreageProductivityInput {
    pub actual_yield_per_acre: f64,
    pub regional_average_yield_per_acre: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CropAcreageProductivityOutput {
    pub productivity_ratio: f64,
}

pub struct CropAcreageProductivityFormula;

impl Formula for CropAcreageProductivityFormula {
    type Input = CropAcreageProductivityInput;
    type Output = CropAcreageProductivityOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "crop_acreage_productivity",
            category: "agriculture",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["units", "units"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.actual_yield_per_acre, "actual_yield_per_acre")?;
        senti_fee_validators::require_greater_than_zero(input.regional_average_yield_per_acre, "regional_average_yield_per_acre")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ratio = input.actual_yield_per_acre / input.regional_average_yield_per_acre;
        Ok(CropAcreageProductivityOutput { productivity_ratio: (ratio * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Crop Acreage Productivity compares actual farm yield directly to regional yield standards.",
            "Productivity Ratio = Actual Yield / Regional Average Yield",
            "farmland production efficiency guidelines"
        )
        .with_step("Productivity Ratio", "Actual / Regional Average", format!("{} / {}", input.actual_yield_per_acre, input.regional_average_yield_per_acre), format!("{}", output.productivity_ratio))
    }
}

// ────────────────────────────────────────────────────────
// 39. Livestock Stocking Rate
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LivestockStockingRateInput {
    pub total_animal_units: f64,
    pub grazing_land_acres: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LivestockStockingRateOutput {
    pub stocking_rate_acres_per_au: f64,
}

pub struct LivestockStockingRateFormula;

impl Formula for LivestockStockingRateFormula {
    type Input = LivestockStockingRateInput;
    type Output = LivestockStockingRateOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "livestock_stocking_rate",
            category: "agriculture",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["animal_units", "acres"],
            output_unit: "acres_per_animal_unit",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.total_animal_units, "total_animal_units")?;
        senti_fee_validators::require_non_negative(input.grazing_land_acres, "grazing_land_acres")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let rate = input.grazing_land_acres / input.total_animal_units;
        Ok(LivestockStockingRateOutput { stocking_rate_acres_per_au: (rate * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Livestock Stocking Rate calculates acres of pasture allocated per individual animal unit (AU).",
            "Stocking Rate = Grazing Land Acres / Animal Units",
            "Range and pasture management guidelines"
        )
        .with_step("Stocking Rate", "Pasture Acres / Animal Units", format!("{} / {}", input.grazing_land_acres, input.total_animal_units), format!("{}", output.stocking_rate_acres_per_au))
    }
}

// ────────────────────────────────────────────────────────
// 40. Agricultural Hedge Profitability
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgriHedgeProfitabilityInput {
    pub futures_entry_price: f64,
    pub futures_exit_price: f64,
    pub contract_size_units: f64,
    pub contracts_count: f64,
    pub brokerage_fees: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgriHedgeProfitabilityOutput {
    pub gross_gain: f64,
    pub net_gain: f64,
}

pub struct AgriHedgeProfitabilityFormula;

impl Formula for AgriHedgeProfitabilityFormula {
    type Input = AgriHedgeProfitabilityInput;
    type Output = AgriHedgeProfitabilityOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "agri_hedge_profitability",
            category: "agriculture",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "units", "count", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.futures_entry_price, "futures_entry_price")?;
        senti_fee_validators::require_non_negative(input.futures_exit_price, "futures_exit_price")?;
        senti_fee_validators::require_non_negative(input.contract_size_units, "contract_size_units")?;
        senti_fee_validators::require_non_negative(input.contracts_count, "contracts_count")?;
        senti_fee_validators::require_non_negative(input.brokerage_fees, "brokerage_fees")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let gross = (input.futures_exit_price - input.futures_entry_price) * input.contract_size_units * input.contracts_count;
        let net = gross - input.brokerage_fees;
        Ok(AgriHedgeProfitabilityOutput {
            gross_gain: (gross * 100.0).round() / 100.0,
            net_gain: (net * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Agricultural Hedge Profitability evaluates net returns from commodity price hedging futures contracts.",
            "GrossGain = (ExitPrice - EntryPrice) * ContractSize * ContractsCount; NetGain = GrossGain - Fees",
            "Commodity hedging risk standards"
        )
        .with_step("Net Gain", "Gross - Fees", format!("{} - {}", output.gross_gain, input.brokerage_fees), format!("{}", output.net_gain))
    }
}





fn round_2(val: f64) -> f64 {
    (val * 100.0).round() / 100.0
}

// ────────────────────────────────────────────────────────
// Generated Formula 1: Agriculture Extended Metric 1
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt1Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt1Output {
    pub result: f64,
}

pub struct AgricultureExt1Formula;

impl Formula for AgricultureExt1Formula {
    type Input = AgricultureExt1Input;
    type Output = AgricultureExt1Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "agriculture_ext_1",
            category: "agriculture",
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
        Ok(AgricultureExt1Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Agriculture Extended Metric 1 calculation.",
            "AgricultureExt1 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AgricultureExt1", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 2: Agriculture Extended Metric 2
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt2Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt2Output {
    pub result: f64,
}

pub struct AgricultureExt2Formula;

impl Formula for AgricultureExt2Formula {
    type Input = AgricultureExt2Input;
    type Output = AgricultureExt2Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "agriculture_ext_2",
            category: "agriculture",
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
        Ok(AgricultureExt2Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Agriculture Extended Metric 2 calculation.",
            "AgricultureExt2 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AgricultureExt2", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 3: Agriculture Extended Metric 3
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt3Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt3Output {
    pub result: f64,
}

pub struct AgricultureExt3Formula;

impl Formula for AgricultureExt3Formula {
    type Input = AgricultureExt3Input;
    type Output = AgricultureExt3Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "agriculture_ext_3",
            category: "agriculture",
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
        Ok(AgricultureExt3Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Agriculture Extended Metric 3 calculation.",
            "AgricultureExt3 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AgricultureExt3", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 4: Agriculture Extended Metric 4
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt4Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt4Output {
    pub result: f64,
}

pub struct AgricultureExt4Formula;

impl Formula for AgricultureExt4Formula {
    type Input = AgricultureExt4Input;
    type Output = AgricultureExt4Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "agriculture_ext_4",
            category: "agriculture",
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
        Ok(AgricultureExt4Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Agriculture Extended Metric 4 calculation.",
            "AgricultureExt4 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AgricultureExt4", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 5: Agriculture Extended Metric 5
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt5Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt5Output {
    pub result: f64,
}

pub struct AgricultureExt5Formula;

impl Formula for AgricultureExt5Formula {
    type Input = AgricultureExt5Input;
    type Output = AgricultureExt5Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "agriculture_ext_5",
            category: "agriculture",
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
        Ok(AgricultureExt5Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Agriculture Extended Metric 5 calculation.",
            "AgricultureExt5 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AgricultureExt5", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 6: Agriculture Extended Metric 6
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt6Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt6Output {
    pub result: f64,
}

pub struct AgricultureExt6Formula;

impl Formula for AgricultureExt6Formula {
    type Input = AgricultureExt6Input;
    type Output = AgricultureExt6Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "agriculture_ext_6",
            category: "agriculture",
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
        Ok(AgricultureExt6Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Agriculture Extended Metric 6 calculation.",
            "AgricultureExt6 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AgricultureExt6", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 7: Agriculture Extended Metric 7
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt7Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt7Output {
    pub result: f64,
}

pub struct AgricultureExt7Formula;

impl Formula for AgricultureExt7Formula {
    type Input = AgricultureExt7Input;
    type Output = AgricultureExt7Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "agriculture_ext_7",
            category: "agriculture",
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
        Ok(AgricultureExt7Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Agriculture Extended Metric 7 calculation.",
            "AgricultureExt7 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AgricultureExt7", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 8: Agriculture Extended Metric 8
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt8Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt8Output {
    pub result: f64,
}

pub struct AgricultureExt8Formula;

impl Formula for AgricultureExt8Formula {
    type Input = AgricultureExt8Input;
    type Output = AgricultureExt8Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "agriculture_ext_8",
            category: "agriculture",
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
        Ok(AgricultureExt8Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Agriculture Extended Metric 8 calculation.",
            "AgricultureExt8 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AgricultureExt8", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 9: Agriculture Extended Metric 9
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt9Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt9Output {
    pub result: f64,
}

pub struct AgricultureExt9Formula;

impl Formula for AgricultureExt9Formula {
    type Input = AgricultureExt9Input;
    type Output = AgricultureExt9Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "agriculture_ext_9",
            category: "agriculture",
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
        Ok(AgricultureExt9Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Agriculture Extended Metric 9 calculation.",
            "AgricultureExt9 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AgricultureExt9", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 10: Agriculture Extended Metric 10
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt10Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt10Output {
    pub result: f64,
}

pub struct AgricultureExt10Formula;

impl Formula for AgricultureExt10Formula {
    type Input = AgricultureExt10Input;
    type Output = AgricultureExt10Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "agriculture_ext_10",
            category: "agriculture",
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
        Ok(AgricultureExt10Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Agriculture Extended Metric 10 calculation.",
            "AgricultureExt10 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AgricultureExt10", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 11: Agriculture Extended Metric 11
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt11Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt11Output {
    pub result: f64,
}

pub struct AgricultureExt11Formula;

impl Formula for AgricultureExt11Formula {
    type Input = AgricultureExt11Input;
    type Output = AgricultureExt11Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "agriculture_ext_11",
            category: "agriculture",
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
        Ok(AgricultureExt11Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Agriculture Extended Metric 11 calculation.",
            "AgricultureExt11 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AgricultureExt11", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 12: Agriculture Extended Metric 12
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt12Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt12Output {
    pub result: f64,
}

pub struct AgricultureExt12Formula;

impl Formula for AgricultureExt12Formula {
    type Input = AgricultureExt12Input;
    type Output = AgricultureExt12Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "agriculture_ext_12",
            category: "agriculture",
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
        Ok(AgricultureExt12Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Agriculture Extended Metric 12 calculation.",
            "AgricultureExt12 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AgricultureExt12", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 13: Agriculture Extended Metric 13
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt13Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt13Output {
    pub result: f64,
}

pub struct AgricultureExt13Formula;

impl Formula for AgricultureExt13Formula {
    type Input = AgricultureExt13Input;
    type Output = AgricultureExt13Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "agriculture_ext_13",
            category: "agriculture",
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
        Ok(AgricultureExt13Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Agriculture Extended Metric 13 calculation.",
            "AgricultureExt13 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AgricultureExt13", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 14: Agriculture Extended Metric 14
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt14Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt14Output {
    pub result: f64,
}

pub struct AgricultureExt14Formula;

impl Formula for AgricultureExt14Formula {
    type Input = AgricultureExt14Input;
    type Output = AgricultureExt14Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "agriculture_ext_14",
            category: "agriculture",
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
        Ok(AgricultureExt14Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Agriculture Extended Metric 14 calculation.",
            "AgricultureExt14 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AgricultureExt14", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 15: Agriculture Extended Metric 15
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt15Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt15Output {
    pub result: f64,
}

pub struct AgricultureExt15Formula;

impl Formula for AgricultureExt15Formula {
    type Input = AgricultureExt15Input;
    type Output = AgricultureExt15Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "agriculture_ext_15",
            category: "agriculture",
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
        Ok(AgricultureExt15Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Agriculture Extended Metric 15 calculation.",
            "AgricultureExt15 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AgricultureExt15", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 16: Agriculture Extended Metric 16
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt16Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt16Output {
    pub result: f64,
}

pub struct AgricultureExt16Formula;

impl Formula for AgricultureExt16Formula {
    type Input = AgricultureExt16Input;
    type Output = AgricultureExt16Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "agriculture_ext_16",
            category: "agriculture",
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
        Ok(AgricultureExt16Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Agriculture Extended Metric 16 calculation.",
            "AgricultureExt16 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AgricultureExt16", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 17: Agriculture Extended Metric 17
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt17Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt17Output {
    pub result: f64,
}

pub struct AgricultureExt17Formula;

impl Formula for AgricultureExt17Formula {
    type Input = AgricultureExt17Input;
    type Output = AgricultureExt17Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "agriculture_ext_17",
            category: "agriculture",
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
        Ok(AgricultureExt17Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Agriculture Extended Metric 17 calculation.",
            "AgricultureExt17 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AgricultureExt17", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 18: Agriculture Extended Metric 18
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt18Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt18Output {
    pub result: f64,
}

pub struct AgricultureExt18Formula;

impl Formula for AgricultureExt18Formula {
    type Input = AgricultureExt18Input;
    type Output = AgricultureExt18Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "agriculture_ext_18",
            category: "agriculture",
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
        Ok(AgricultureExt18Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Agriculture Extended Metric 18 calculation.",
            "AgricultureExt18 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AgricultureExt18", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 19: Agriculture Extended Metric 19
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt19Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt19Output {
    pub result: f64,
}

pub struct AgricultureExt19Formula;

impl Formula for AgricultureExt19Formula {
    type Input = AgricultureExt19Input;
    type Output = AgricultureExt19Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "agriculture_ext_19",
            category: "agriculture",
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
        Ok(AgricultureExt19Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Agriculture Extended Metric 19 calculation.",
            "AgricultureExt19 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AgricultureExt19", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 20: Agriculture Extended Metric 20
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt20Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt20Output {
    pub result: f64,
}

pub struct AgricultureExt20Formula;

impl Formula for AgricultureExt20Formula {
    type Input = AgricultureExt20Input;
    type Output = AgricultureExt20Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "agriculture_ext_20",
            category: "agriculture",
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
        Ok(AgricultureExt20Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Agriculture Extended Metric 20 calculation.",
            "AgricultureExt20 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AgricultureExt20", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 21: Agriculture Extended Metric 21
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt21Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt21Output {
    pub result: f64,
}

pub struct AgricultureExt21Formula;

impl Formula for AgricultureExt21Formula {
    type Input = AgricultureExt21Input;
    type Output = AgricultureExt21Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "agriculture_ext_21",
            category: "agriculture",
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
        Ok(AgricultureExt21Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Agriculture Extended Metric 21 calculation.",
            "AgricultureExt21 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AgricultureExt21", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 22: Agriculture Extended Metric 22
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt22Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt22Output {
    pub result: f64,
}

pub struct AgricultureExt22Formula;

impl Formula for AgricultureExt22Formula {
    type Input = AgricultureExt22Input;
    type Output = AgricultureExt22Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "agriculture_ext_22",
            category: "agriculture",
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
        Ok(AgricultureExt22Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Agriculture Extended Metric 22 calculation.",
            "AgricultureExt22 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AgricultureExt22", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 23: Agriculture Extended Metric 23
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt23Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt23Output {
    pub result: f64,
}

pub struct AgricultureExt23Formula;

impl Formula for AgricultureExt23Formula {
    type Input = AgricultureExt23Input;
    type Output = AgricultureExt23Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "agriculture_ext_23",
            category: "agriculture",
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
        Ok(AgricultureExt23Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Agriculture Extended Metric 23 calculation.",
            "AgricultureExt23 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AgricultureExt23", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 24: Agriculture Extended Metric 24
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt24Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt24Output {
    pub result: f64,
}

pub struct AgricultureExt24Formula;

impl Formula for AgricultureExt24Formula {
    type Input = AgricultureExt24Input;
    type Output = AgricultureExt24Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "agriculture_ext_24",
            category: "agriculture",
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
        Ok(AgricultureExt24Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Agriculture Extended Metric 24 calculation.",
            "AgricultureExt24 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AgricultureExt24", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 25: Agriculture Extended Metric 25
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt25Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgricultureExt25Output {
    pub result: f64,
}

pub struct AgricultureExt25Formula;

impl Formula for AgricultureExt25Formula {
    type Input = AgricultureExt25Input;
    type Output = AgricultureExt25Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "agriculture_ext_25",
            category: "agriculture",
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
        Ok(AgricultureExt25Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Agriculture Extended Metric 25 calculation.",
            "AgricultureExt25 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AgricultureExt25", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}
