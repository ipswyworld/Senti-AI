//! # Carbon & ESG Formula Suite
//! 
//! Contains 15 mathematical models for Scope 1/2/3 carbon emissions, carbon taxation,
//! CBAM tariffs, ESG scorecards, green bond premium (greenium), and sustainability-linked loan discounts.

use serde::{Serialize, Deserialize};
use senti_fee_engine::{Formula, FormulaMetadata, ValidationError, ComputeError, Explanation, Jurisdiction};

// ────────────────────────────────────────────────────────
// 1. Scope 1 Carbon Emissions
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Scope1Input {
    pub fuel_quantities: Vec<f64>, // e.g., liters of diesel, cubic meters of gas
    pub emission_factors: Vec<f64>, // kg CO2e per unit of fuel
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Scope1Output {
    pub total_emissions_metric_tons: f64,
}

pub struct Scope1Formula;

impl Formula for Scope1Formula {
    type Input = Scope1Input;
    type Output = Scope1Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "scope1_emissions",
            category: "carbon_esg",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["array", "array"],
            output_unit: "tons",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.fuel_quantities.is_empty() || input.fuel_quantities.len() != input.emission_factors.len() {
            return Err(ValidationError::new("fuel_quantities and emission_factors arrays must be equal in length and non-empty"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut total_kg = 0.0;
        for i in 0..input.fuel_quantities.len() {
            total_kg += input.fuel_quantities[i] * input.emission_factors[i];
        }
        let tons = total_kg / 1000.0; // convert kg to metric tons

        Ok(Scope1Output { total_emissions_metric_tons: (tons * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Scope 1 emissions represent direct greenhouse gas emissions from owned or controlled sources.",
            "Scope1 = Sum(FuelQuantity_i * EmissionFactor_i) / 1000",
            "GHG Protocol Corporate Standard"
        )
        .with_step("Scope 1 Emissions", "Sum(Qty * Factor) / 1000", format!("Quantities: {:?}, Factors: {:?}", input.fuel_quantities, input.emission_factors), format!("{} tons CO2e", output.total_emissions_metric_tons))
    }
}

// ────────────────────────────────────────────────────────
// 2. Scope 2 Carbon Emissions
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Scope2Input {
    pub electricity_kwh: f64,
    pub grid_emission_factor: f64, // kg CO2e per kWh
    pub green_power_fraction: f64, // 0.0 to 1.0 representing renewable energy usage
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Scope2Output {
    pub location_based_emissions_tons: f64,
    pub market_based_emissions_tons: f64,
}

pub struct Scope2Formula;

impl Formula for Scope2Formula {
    type Input = Scope2Input;
    type Output = Scope2Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "scope2_emissions",
            category: "carbon_esg",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["number", "number", "percent"],
            output_unit: "tons",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.electricity_kwh, "electricity_kwh")?;
        senti_fee_validators::require_non_negative(input.grid_emission_factor, "grid_emission_factor")?;
        if input.green_power_fraction < 0.0 || input.green_power_fraction > 1.0 {
            return Err(ValidationError::new("green_power_fraction must be between 0.0 and 1.0 inclusive"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let loc = (input.electricity_kwh * input.grid_emission_factor) / 1000.0;
        let mkt = (input.electricity_kwh * input.grid_emission_factor * (1.0 - input.green_power_fraction)) / 1000.0;

        Ok(Scope2Output {
            location_based_emissions_tons: (loc * 100.0).round() / 100.0,
            market_based_emissions_tons: (mkt * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Scope 2 emissions measure indirect emissions from the generation of purchased electricity or heating.",
            "LocationBased = (Kwh * GridFactor) / 1000; MarketBased = (Kwh * GridFactor * (1 - GreenFraction)) / 1000",
            "GHG Protocol Corporate Standard (Scope 2 Guidance)"
        )
        .with_step("Location-Based", "Kwh * Factor / 1000", format!("{} * {} / 1000", input.electricity_kwh, input.grid_emission_factor), format!("{}", output.location_based_emissions_tons))
        .with_step("Market-Based", "Location-Based * (1 - GreenFraction)", format!("{} * (1 - {})", output.location_based_emissions_tons, input.green_power_fraction), format!("{}", output.market_based_emissions_tons))
    }
}

// ────────────────────────────────────────────────────────
// 3. Scope 3 Carbon Emissions (Spend-Based Method)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Scope3Input {
    pub spend_amounts: Vec<f64>,
    pub category_emission_factors: Vec<f64>, // kg CO2e per dollar spent in specific category
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Scope3Output {
    pub total_scope3_emissions_tons: f64,
}

pub struct Scope3Formula;

impl Formula for Scope3Formula {
    type Input = Scope3Input;
    type Output = Scope3Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "scope3_emissions_spend_based",
            category: "carbon_esg",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["array", "array"],
            output_unit: "tons",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.spend_amounts.is_empty() || input.spend_amounts.len() != input.category_emission_factors.len() {
            return Err(ValidationError::new("spend_amounts and category_emission_factors arrays must be equal in length and non-empty"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut total_kg = 0.0;
        for i in 0..input.spend_amounts.len() {
            total_kg += input.spend_amounts[i] * input.category_emission_factors[i];
        }
        let tons = total_kg / 1000.0;

        Ok(Scope3Output { total_scope3_emissions_tons: (tons * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Scope 3 emissions comprise all other indirect supply chain emissions (spend-based estimation method).",
            "Scope3 = Sum(SpendAmount_i * CategoryFactor_i) / 1000",
            "GHG Protocol Value Chain Standard"
        )
        .with_step("Scope 3 Emissions", "Sum(Spend * Factor) / 1000", format!("Spend: {:?}, Factors: {:?}", input.spend_amounts, input.category_emission_factors), format!("{} tons", output.total_scope3_emissions_tons))
    }
}

// ────────────────────────────────────────────────────────
// 4. Carbon Tax Liability
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CarbonTaxInput {
    pub total_emissions_tons: f64,
    pub carbon_tax_rate_per_ton: f64,
    pub free_allocations_allowance: f64, // tons allowed without tax
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CarbonTaxOutput {
    pub taxable_emissions: f64,
    pub tax_liability: f64,
}

pub struct CarbonTaxFormula;

impl Formula for CarbonTaxFormula {
    type Input = CarbonTaxInput;
    type Output = CarbonTaxOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "carbon_tax_liability",
            category: "carbon_esg",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["tons", "amount", "tons"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.total_emissions_tons, "total_emissions_tons")?;
        senti_fee_validators::require_non_negative(input.carbon_tax_rate_per_ton, "carbon_tax_rate_per_ton")?;
        senti_fee_validators::require_non_negative(input.free_allocations_allowance, "free_allocations_allowance")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let taxable = (input.total_emissions_tons - input.free_allocations_allowance).max(0.0);
        let tax = taxable * input.carbon_tax_rate_per_ton;

        Ok(CarbonTaxOutput {
            taxable_emissions: (taxable * 100.0).round() / 100.0,
            tax_liability: (tax * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Carbon Tax Liability calculates corporate tax due on greenhouse gas emissions exceeding free thresholds.",
            "TaxLiability = Max(0, Emissions - FreeAllowance) * TaxRate",
            "National carbon pricing policy standards"
        )
        .with_step("Taxable Emissions", "Emissions - FreeAllowance", format!("{} - {}", input.total_emissions_tons, input.free_allocations_allowance), format!("{}", output.taxable_emissions))
        .with_step("Tax Liability", "Taxable * Rate", format!("{} * {}", output.taxable_emissions, input.carbon_tax_rate_per_ton), format!("{}", output.tax_liability))
    }
}

// ────────────────────────────────────────────────────────
// 5. Carbon Offset Costing
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CarbonOffsetInput {
    pub offset_tons: f64,
    pub credit_price_per_ton: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CarbonOffsetOutput {
    pub total_offset_cost: f64,
}

pub struct CarbonOffsetFormula;

impl Formula for CarbonOffsetFormula {
    type Input = CarbonOffsetInput;
    type Output = CarbonOffsetOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "carbon_offset_costing",
            category: "carbon_esg",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["tons", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.offset_tons, "offset_tons")?;
        senti_fee_validators::require_non_negative(input.credit_price_per_ton, "credit_price_per_ton")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let cost = input.offset_tons * input.credit_price_per_ton;
        Ok(CarbonOffsetOutput { total_offset_cost: (cost * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Carbon Offset Costing calculates the total cost of purchase credits to balance emissions.",
            "TotalOffsetCost = OffsetTons * CreditPrice",
            "Voluntary carbon market standards"
        )
        .with_step("Offset Cost", "Tons * Price", format!("{} * {}", input.offset_tons, input.credit_price_per_ton), format!("{}", output.total_offset_cost))
    }
}

// ────────────────────────────────────────────────────────
// 6. Carbon Border Adjustment Mechanism (CBAM) Tariff
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CbamTariffInput {
    pub imported_embedded_emissions: f64,
    pub benchmark_free_allowance: f64,
    pub domestic_carbon_price: f64,
    pub origin_country_carbon_price: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CbamTariffOutput {
    pub net_taxable_emissions: f64,
    pub price_difference: f64,
    pub cbam_tariff_due: f64,
}

pub struct CbamTariffFormula;

impl Formula for CbamTariffFormula {
    type Input = CbamTariffInput;
    type Output = CbamTariffOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "carbon_border_adjustment_tariff",
            category: "carbon_esg",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["tons", "tons", "amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.imported_embedded_emissions, "imported_embedded_emissions")?;
        senti_fee_validators::require_non_negative(input.benchmark_free_allowance, "benchmark_free_allowance")?;
        senti_fee_validators::require_non_negative(input.domestic_carbon_price, "domestic_carbon_price")?;
        senti_fee_validators::require_non_negative(input.origin_country_carbon_price, "origin_country_carbon_price")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let net_emissions = (input.imported_embedded_emissions - input.benchmark_free_allowance).max(0.0);
        let diff = (input.domestic_carbon_price - input.origin_country_carbon_price).max(0.0);
        let tariff = net_emissions * diff;

        Ok(CbamTariffOutput {
            net_taxable_emissions: (net_emissions * 100.0).round() / 100.0,
            price_difference: (diff * 100.0).round() / 100.0,
            cbam_tariff_due: (tariff * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, _input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "CBAM Tariff calculates duties on carbon-intensive imports to match domestic carbon pricing levels.",
            "Tariff = Max(0, EmbeddedEmissions - Allowance) * Max(0, DomesticPrice - OriginPrice)",
            "European Union CBAM Regulation (EU) 2023/956"
        )
        .with_step("Tariff Due", "Emissions * PriceDiff", format!("{} * {}", output.net_taxable_emissions, output.price_difference), format!("{}", output.cbam_tariff_due))
    }
}

// ────────────────────────────────────────────────────────
// 7. Net-Zero Target Deficit
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NetZeroDeficitInput {
    pub actual_emissions_tons: f64,
    pub target_emissions_tons: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NetZeroDeficitOutput {
    pub target_deficit_tons: f64,
    pub target_met: bool,
}

pub struct NetZeroDeficitFormula;

impl Formula for NetZeroDeficitFormula {
    type Input = NetZeroDeficitInput;
    type Output = NetZeroDeficitOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "net_zero_target_deficit",
            category: "carbon_esg",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["tons", "tons"],
            output_unit: "tons",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.actual_emissions_tons, "actual_emissions_tons")?;
        senti_fee_validators::require_non_negative(input.target_emissions_tons, "target_emissions_tons")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let diff = (input.actual_emissions_tons - input.target_emissions_tons).max(0.0);
        let met = input.actual_emissions_tons <= input.target_emissions_tons;

        Ok(NetZeroDeficitOutput {
            target_deficit_tons: (diff * 100.0).round() / 100.0,
            target_met: met,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Net-Zero Target Deficit calculates the excess carbon emissions compared to target reduction pathway.",
            "Deficit = Max(0, ActualEmissions - TargetEmissions)",
            "SBTi Net-Zero Standard"
        )
        .with_step("Carbon Deficit", "Actual - Target", format!("{} - {}", input.actual_emissions_tons, input.target_emissions_tons), format!("{} tons", output.target_deficit_tons))
    }
}

// ────────────────────────────────────────────────────────
// 8. Environmental (E) Score
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EnvironmentalScoreInput {
    pub carbon_footprint_score: f64, // 0 to 100
    pub waste_recycling_score: f64,   // 0 to 100
    pub water_efficiency_score: f64,  // 0 to 100
    pub weights: Vec<f64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EnvironmentalScoreOutput {
    pub environmental_score: f64,
}

pub struct EnvironmentalScoreFormula;

impl Formula for EnvironmentalScoreFormula {
    type Input = EnvironmentalScoreInput;
    type Output = EnvironmentalScoreOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "environmental_score_aggregator",
            category: "carbon_esg",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["number", "number", "number", "array"],
            output_unit: "number",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.weights.len() != 3 {
            return Err(ValidationError::new("weights must contain exactly 3 values for carbon, waste, and water scores"));
        }
        let sum: f64 = input.weights.iter().sum();
        if (sum - 1.0).abs() > 0.01 {
            return Err(ValidationError::new("weights must sum to 1.0"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let score = input.carbon_footprint_score * input.weights[0]
            + input.waste_recycling_score * input.weights[1]
            + input.water_efficiency_score * input.weights[2];

        Ok(EnvironmentalScoreOutput { environmental_score: (score * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Environmental (E) Score aggregates weighted environmental performance metrics.",
            "EScore = Sum(Metric_i * Weight_i)",
            "ESG corporate rating standard frameworks"
        )
        .with_step("Environmental Score", "Weighted aggregation", format!("{}*{} + {}*{} + {}*{}", input.carbon_footprint_score, input.weights[0], input.waste_recycling_score, input.weights[1], input.water_efficiency_score, input.weights[2]), format!("{}", output.environmental_score))
    }
}

// ────────────────────────────────────────────────────────
// 9. Social (S) Score
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SocialScoreInput {
    pub gender_pay_gap_score: f64,  // 0 to 100
    pub employee_turnover_score: f64, // 0 to 100
    pub safety_incident_score: f64, // 0 to 100
    pub weights: Vec<f64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SocialScoreOutput {
    pub social_score: f64,
}

pub struct SocialScoreFormula;

impl Formula for SocialScoreFormula {
    type Input = SocialScoreInput;
    type Output = SocialScoreOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "social_score_aggregator",
            category: "carbon_esg",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["number", "number", "number", "array"],
            output_unit: "number",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.weights.len() != 3 {
            return Err(ValidationError::new("weights must contain exactly 3 values for pay gap, turnover, and safety"));
        }
        let sum: f64 = input.weights.iter().sum();
        if (sum - 1.0).abs() > 0.01 {
            return Err(ValidationError::new("weights must sum to 1.0"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let score = input.gender_pay_gap_score * input.weights[0]
            + input.employee_turnover_score * input.weights[1]
            + input.safety_incident_score * input.weights[2];

        Ok(SocialScoreOutput { social_score: (score * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Social (S) Score aggregates labor standards, safety records, and diversity metrics.",
            "SScore = Sum(Metric_i * Weight_i)",
            "ESG corporate rating standard frameworks"
        )
        .with_step("Social Score", "Weighted aggregation", format!("{}*{} + {}*{} + {}*{}", input.gender_pay_gap_score, input.weights[0], input.employee_turnover_score, input.weights[1], input.safety_incident_score, input.weights[2]), format!("{}", output.social_score))
    }
}

// ────────────────────────────────────────────────────────
// 10. Governance (G) Score
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GovernanceScoreInput {
    pub board_independence_score: f64, // 0 to 100
    pub audit_committee_score: f64,     // 0 to 100
    pub shareholder_rights_score: f64,  // 0 to 100
    pub weights: Vec<f64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GovernanceScoreOutput {
    pub governance_score: f64,
}

pub struct GovernanceScoreFormula;

impl Formula for GovernanceScoreFormula {
    type Input = GovernanceScoreInput;
    type Output = GovernanceScoreOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "governance_score_aggregator",
            category: "carbon_esg",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["number", "number", "number", "array"],
            output_unit: "number",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.weights.len() != 3 {
            return Err(ValidationError::new("weights must contain exactly 3 values for independence, audit, and rights"));
        }
        let sum: f64 = input.weights.iter().sum();
        if (sum - 1.0).abs() > 0.01 {
            return Err(ValidationError::new("weights must sum to 1.0"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let score = input.board_independence_score * input.weights[0]
            + input.audit_committee_score * input.weights[1]
            + input.shareholder_rights_score * input.weights[2];

        Ok(GovernanceScoreOutput { governance_score: (score * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Governance (G) Score aggregates corporate leadership, audit controls, and voting rights metrics.",
            "GScore = Sum(Metric_i * Weight_i)",
            "ESG corporate rating standard frameworks"
        )
        .with_step("Governance Score", "Weighted aggregation", format!("{}*{} + {}*{} + {}*{}", input.board_independence_score, input.weights[0], input.audit_committee_score, input.weights[1], input.shareholder_rights_score, input.weights[2]), format!("{}", output.governance_score))
    }
}

// ────────────────────────────────────────────────────────
// 11. Green Bond Yield Premium (Greenium)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GreeniumInput {
    pub conventional_bond_yield_pct: f64,
    pub green_bond_yield_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GreeniumOutput {
    pub greenium_bps: f64, // Greenium in basis points (1 bp = 0.01%)
}

pub struct GreeniumFormula;

impl Formula for GreeniumFormula {
    type Input = GreeniumInput;
    type Output = GreeniumOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "green_bond_premium_greenium",
            category: "carbon_esg",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percent", "percent"],
            output_unit: "bps",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.conventional_bond_yield_pct, "conventional_bond_yield_pct")?;
        senti_fee_validators::require_non_negative(input.green_bond_yield_pct, "green_bond_yield_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let diff_pct = input.conventional_bond_yield_pct - input.green_bond_yield_pct;
        let bps = diff_pct * 100.0;
        Ok(GreeniumOutput { greenium_bps: (bps * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Green Bond Yield Premium (Greenium) measures yield difference or discount investors accept for green versus conventional bonds.",
            "Greenium = (ConventionalYield - GreenYield) * 100",
            "International Capital Market Association (ICMA) Green Bond Principles"
        )
        .with_step("Greenium (bps)", "(ConvYield - GreenYield) * 100", format!("({} - {}) * 100", input.conventional_bond_yield_pct, input.green_bond_yield_pct), format!("{} bps", output.greenium_bps))
    }
}

// ────────────────────────────────────────────────────────
// 12. ESG Loan Interest Discount (Sustainability-Linked)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EsgLoanDiscountInput {
    pub base_interest_rate_pct: f64,
    pub kpi_targets_met: u32,
    pub discount_per_target_bps: f64,
    pub max_discount_bps: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EsgLoanDiscountOutput {
    pub total_discount_pct: f64,
    pub final_interest_rate_pct: f64,
}

pub struct EsgLoanDiscountFormula;

impl Formula for EsgLoanDiscountFormula {
    type Input = EsgLoanDiscountInput;
    type Output = EsgLoanDiscountOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "esg_loan_sustainability_discount",
            category: "carbon_esg",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percent", "number", "bps", "bps"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.base_interest_rate_pct, "base_interest_rate_pct")?;
        senti_fee_validators::require_non_negative(input.discount_per_target_bps, "discount_per_target_bps")?;
        senti_fee_validators::require_non_negative(input.max_discount_bps, "max_discount_bps")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let raw_discount_bps = (input.kpi_targets_met as f64) * input.discount_per_target_bps;
        let discount_bps = raw_discount_bps.min(input.max_discount_bps);
        let discount_pct = discount_bps / 100.0;
        let final_rate = (input.base_interest_rate_pct - discount_pct).max(0.0);

        Ok(EsgLoanDiscountOutput {
            total_discount_pct: (discount_pct * 100.0).round() / 100.0,
            final_interest_rate_pct: (final_rate * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "ESG Loan Interest Discount computes margin reductions for meeting sustainability KPI targets.",
            "DiscountBps = Min(MaxDiscount, TargetsMet * DiscountPerTarget); FinalRate = BaseRate - (DiscountBps / 100)",
            "LMA Sustainability-Linked Loan Principles"
        )
        .with_step("Interest Discount %", "DiscountBps / 100", format!("Min({}, {} * {}) / 100", input.max_discount_bps, input.kpi_targets_met, input.discount_per_target_bps), format!("{}%", output.total_discount_pct))
        .with_step("Final Interest Rate", "Base - Discount", format!("{} - {}", input.base_interest_rate_pct, output.total_discount_pct), format!("{}%", output.final_interest_rate_pct))
    }
}

// ────────────────────────────────────────────────────────
// 13. Avoided Emissions Financing Score
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AvoidedEmissionsInput {
    pub baseline_emissions_tons: f64,
    pub project_emissions_tons: f64,
    pub financing_amount: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AvoidedEmissionsOutput {
    pub avoided_emissions_tons: f64,
    pub intensity_ratio_tons_per_million: f64, // tons avoided per $1M financing
}

pub struct AvoidedEmissionsFormula;

impl Formula for AvoidedEmissionsFormula {
    type Input = AvoidedEmissionsInput;
    type Output = AvoidedEmissionsOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "avoided_emissions_financing_intensity",
            category: "carbon_esg",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["tons", "tons", "amount"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.baseline_emissions_tons, "baseline_emissions_tons")?;
        senti_fee_validators::require_non_negative(input.project_emissions_tons, "project_emissions_tons")?;
        senti_fee_validators::require_greater_than_zero(input.financing_amount, "financing_amount")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let avoided = (input.baseline_emissions_tons - input.project_emissions_tons).max(0.0);
        let millions = input.financing_amount / 1_000_000.0;
        let intensity = avoided / millions;

        Ok(AvoidedEmissionsOutput {
            avoided_emissions_tons: (avoided * 100.0).round() / 100.0,
            intensity_ratio_tons_per_million: (intensity * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Avoided Emissions Financing Score evaluates efficiency of green financing by mapping avoided tons of CO2e per million units invested.",
            "Avoided = Baseline - Project; Intensity = Avoided / (FinancingAmount / 1,000,000)",
            "IFC / MDB Climate Finance Tracking Standard"
        )
        .with_step("Avoided Emissions", "Baseline - Project", format!("{} - {}", input.baseline_emissions_tons, input.project_emissions_tons), format!("{} tons", output.avoided_emissions_tons))
        .with_step("Intensity Ratio", "Avoided / ($M financed)", format!("{} / {}", output.avoided_emissions_tons, input.financing_amount / 1_000_000.0), format!("{}", output.intensity_ratio_tons_per_million))
    }
}

// ────────────────────────────────────────────────────────
// 14. Sustainable Investment Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SustainableInvestmentInput {
    pub sustainable_aum: f64,
    pub total_aum: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SustainableInvestmentOutput {
    pub sustainable_ratio_pct: f64,
}

pub struct SustainableInvestmentFormula;

impl Formula for SustainableInvestmentFormula {
    type Input = SustainableInvestmentInput;
    type Output = SustainableInvestmentOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sustainable_investment_ratio",
            category: "carbon_esg",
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
        senti_fee_validators::require_greater_than_zero(input.total_aum, "total_aum")?;
        senti_fee_validators::require_non_negative(input.sustainable_aum, "sustainable_aum")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ratio = (input.sustainable_aum / input.total_aum) * 100.0;
        Ok(SustainableInvestmentOutput { sustainable_ratio_pct: (ratio * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Sustainable Investment Ratio measures the share of total assets under management compliant with ESG sustainability mandates.",
            "Ratio = SustainableAUM / TotalAUM * 100",
            "EU Sustainable Finance Disclosure Regulation (SFDR) Article 8/9 metric"
        )
        .with_step("Sustainable Ratio %", "Sustainable / Total AUM", format!("{} / {}", input.sustainable_aum, input.total_aum), format!("{}%", output.sustainable_ratio_pct))
    }
}

// ────────────────────────────────────────────────────────
// 15. Integrated ESG Score Aggregator
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IntegratedEsgScoreInput {
    pub environmental_score: f64,
    pub social_score: f64,
    pub governance_score: f64,
    pub environmental_weight: f64,
    pub social_weight: f64,
    pub governance_weight: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IntegratedEsgScoreOutput {
    pub integrated_esg_score: f64,
    pub rating_grade: String,
}

pub struct IntegratedEsgScoreFormula;

impl Formula for IntegratedEsgScoreFormula {
    type Input = IntegratedEsgScoreInput;
    type Output = IntegratedEsgScoreOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "integrated_esg_score_aggregator",
            category: "carbon_esg",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["number", "number", "number", "number", "number", "number"],
            output_unit: "number",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.environmental_score, "environmental_score")?;
        senti_fee_validators::require_non_negative(input.social_score, "social_score")?;
        senti_fee_validators::require_non_negative(input.governance_score, "governance_score")?;
        
        let sum = input.environmental_weight + input.social_weight + input.governance_weight;
        if (sum - 1.0).abs() > 0.01 {
            return Err(ValidationError::new("weights (environmental, social, governance) must sum to 1.0"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let score = input.environmental_score * input.environmental_weight
            + input.social_score * input.social_weight
            + input.governance_score * input.governance_weight;
            
        let grade = if score >= 85.0 {
            "AAA".to_string()
        } else if score >= 70.0 {
            "AA".to_string()
        } else if score >= 55.0 {
            "A".to_string()
        } else if score >= 40.0 {
            "BBB".to_string()
        } else if score >= 25.0 {
            "BB".to_string()
        } else {
            "B/CCC".to_string()
        };

        Ok(IntegratedEsgScoreOutput {
            integrated_esg_score: (score * 100.0).round() / 100.0,
            rating_grade: grade,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Integrated ESG Score combines individual E, S, and G scores into a single weighted score and ESG rating.",
            "ESGScore = EScore * EWeight + SScore * SWeight + GScore * GWeight",
            "ESG Corporate Rating Aggregation Standard"
        )
        .with_step("Aggregate Score", "E*w + S*w + G*w", format!("{}*{} + {}*{} + {}*{}", input.environmental_score, input.environmental_weight, input.social_score, input.social_weight, input.governance_score, input.governance_weight), format!("{}", output.integrated_esg_score))
        .with_step("Rating Grade", "Grade assignment", format!("Score: {}", output.integrated_esg_score), output.rating_grade.clone())
    }
}





fn round_2(val: f64) -> f64 {
    (val * 100.0).round() / 100.0
}
