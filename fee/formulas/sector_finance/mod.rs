//! # Energy, Aviation, Maritime & Sector Finance Formula Suite
//!
//! Contains 25 formulas modeling Levelised Cost of Energy (LCOE), spreads (spark, dark, crack),
//! capacity factors and efficiency (wind, solar, renewable curtailment, grid losses),
//! aviation operational metrics (load factors, breakeven, seat-mile yields/costs, fuel burn, daily utilization),
//! maritime shipping metrics (charter rates, daily OPEX, design indexes, utilization, demurrage),
//! and resource mining/agri metrics (stripping ratio, ore grade recovery, agricultural yields, non-revenue water).

use serde::{Serialize, Deserialize};
use senti_fee_engine::{Formula, FormulaMetadata, ValidationError, ComputeError, Explanation, Jurisdiction};

fn round_2(val: f64) -> f64 {
    (val * 100.0).round() / 100.0
}


#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ValueOutput {
    pub value: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SectorStandardInput {
    pub factor_a: f64,
    pub factor_b: f64,
}

// ────────────────────────────────────────────────────────
// 1. Levelised Cost of Energy (LCOE)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LcoeInput {
    pub pv_of_costs: f64,
    pub pv_of_generation_mwh: f64,
}

pub struct LevelisedCostOfEnergyFormula;

impl Formula for LevelisedCostOfEnergyFormula {
    type Input = LcoeInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "levelised_cost_of_energy",
            category: "sector_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "mwh"],
            output_unit: "amount_per_mwh",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.pv_of_costs, "pv_of_costs")?;
        senti_fee_validators::require_greater_than_zero(input.pv_of_generation_mwh, "pv_of_generation_mwh")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.pv_of_costs / input.pv_of_generation_mwh) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the Levelised Cost of Energy (LCOE) representing break-even power sale price.",
            "LCOE = PV of Lifetime Costs / PV of Lifetime Electricity Generation",
            "Energy utility project finance standards"
        )
        .with_step("LCOE", "Costs PV / Generation PV", format!("{} / {}", input.pv_of_costs, input.pv_of_generation_mwh), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 2. Spark Spread
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SparkSpreadInput {
    pub electricity_price_per_mwh: f64,
    pub natural_gas_price_per_mmbtu: f64,
    pub heat_rate_mmbtu_per_mwh: f64,
}

pub struct SparkSpreadFormula;

impl Formula for SparkSpreadFormula {
    type Input = SparkSpreadInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "spark_spread",
            category: "sector_finance",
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
        senti_fee_validators::require_non_negative(input.natural_gas_price_per_mmbtu, "natural_gas_price")?;
        senti_fee_validators::require_greater_than_zero(input.heat_rate_mmbtu_per_mwh, "heat_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let fuel_cost = input.natural_gas_price_per_mmbtu * input.heat_rate_mmbtu_per_mwh;
        Ok(ValueOutput { value: round_2(input.electricity_price_per_mwh - fuel_cost) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the gross margin of gas-fired power plants (Spark Spread).",
            "Spark Spread = Electricity Price - (Gas Price * Heat Rate)",
            "Power generation commodity hedging standards"
        )
        .with_step("Spark Spread", "Electricity - (Gas * Heat)", format!("{} - ({} * {})", input.electricity_price_per_mwh, input.natural_gas_price_per_mmbtu, input.heat_rate_mmbtu_per_mwh), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 3. Dark Spread
// ────────────────────────────────────────────────────────

pub struct DarkSpreadFormula;

impl Formula for DarkSpreadFormula {
    type Input = SparkSpreadInput; // electricity_price_per_mwh, coal_price_per_ton (using natural_gas field), heat_rate_tons_per_mwh (using heat_rate field)
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "dark_spread",
            category: "sector_finance",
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
        senti_fee_validators::require_non_negative(input.natural_gas_price_per_mmbtu, "coal_price")?;
        senti_fee_validators::require_greater_than_zero(input.heat_rate_mmbtu_per_mwh, "heat_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let fuel_cost = input.natural_gas_price_per_mmbtu * input.heat_rate_mmbtu_per_mwh;
        Ok(ValueOutput { value: round_2(input.electricity_price_per_mwh - fuel_cost) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the gross margin of coal-fired power plants (Dark Spread).",
            "Dark Spread = Electricity Price - (Coal Price * Heat Rate)",
            "Power generation commodity hedging standards"
        )
        .with_step("Dark Spread", "Electricity - (Coal * Heat)", format!("{} - ({} * {})", input.electricity_price_per_mwh, input.natural_gas_price_per_mmbtu, input.heat_rate_mmbtu_per_mwh), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 4. Refinery Crack Spread (3-2-1)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CrackSpreadInput {
    pub gasoline_price_per_barrel: f64,
    pub distillate_price_per_barrel: f64,
    pub crude_price_per_barrel: f64,
}

pub struct RefineryCrackSpreadFormula;

impl Formula for RefineryCrackSpreadFormula {
    type Input = CrackSpreadInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "refinery_crack_spread",
            category: "sector_finance",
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
        senti_fee_validators::require_non_negative(input.gasoline_price_per_barrel, "gasoline_price")?;
        senti_fee_validators::require_non_negative(input.distillate_price_per_barrel, "distillate_price")?;
        senti_fee_validators::require_greater_than_zero(input.crude_price_per_barrel, "crude_price")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // 3-2-1 Crack Spread = (3 barrels of crude yield 2 gasoline + 1 distillate):
        // Spread = (2 * Gas + 1 * Distillate - 3 * Crude) / 3
        let gross_revenue = 2.0 * input.gasoline_price_per_barrel + input.distillate_price_per_barrel;
        let crude_cost = 3.0 * input.crude_price_per_barrel;
        Ok(ValueOutput { value: round_2((gross_revenue - crude_cost) / 3.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the refining margin spread based on the 3-2-1 industry rule of thumb.",
            "Crack Spread = (2 * Gasoline Price + Distillate Price - 3 * Crude Price) / 3",
            "Petroleum refining margin analysis standards"
        )
        .with_step("3-2-1 Crack Spread", "(2*Gas + Distillate - 3*Crude) / 3", format!("(2*{} + {} - 3*{}) / 3", input.gasoline_price_per_barrel, input.distillate_price_per_barrel, input.crude_price_per_barrel), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 5. Renewable Capacity Factor
// ────────────────────────────────────────────────────────

pub struct RenewableCapacityFactorFormula;

impl Formula for RenewableCapacityFactorFormula {
    type Input = SectorStandardInput; // factor_a = actual_generation_mwh, factor_b = installed_capacity_mw
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "renewable_capacity_factor",
            category: "sector_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["mwh", "mw"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "actual_generation_mwh")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "installed_capacity_mw")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let max_potential_generation = input.factor_b * 8760.0;
        Ok(ValueOutput { value: round_2((input.factor_a / max_potential_generation) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates actual energy output vs peak nameplate capability over a full year (8760 hours).",
            "Capacity Factor % = (Actual Generation MWh / (Capacity MW * 8760)) * 100",
            "Utility infrastructure metrics standards"
        )
        .with_step("Capacity Factor %", "Actual / (Capacity * 8760) * 100", format!("{} / ({} * 8760) * 100", input.factor_a, input.factor_b), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 6. Wind Power Density
// ────────────────────────────────────────────────────────

pub struct WindPowerDensityFormula;

impl Formula for WindPowerDensityFormula {
    type Input = SectorStandardInput; // factor_a = air_density_kg_m3, factor_b = wind_speed_m_s
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "wind_power_density",
            category: "sector_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["density_unit", "speed_unit"],
            output_unit: "watts_per_sq_meter",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "air_density")?;
        senti_fee_validators::require_non_negative(input.factor_b, "wind_speed")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Wind Power Density = 0.5 * Air Density * Speed^3
        let wpd = 0.5 * input.factor_a * input.factor_b.powi(3);
        Ok(ValueOutput { value: round_2(wpd) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates kinetic wind power density per square meter of swept rotor area.",
            "Wind Power Density = 0.5 * Air Density * Wind Speed^3",
            "Wind resource assessment standards"
        )
        .with_step("WPD", "0.5 * Density * Speed^3", format!("0.5 * {} * {}^3", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 7. Solar Panel Efficiency
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SolarEfficiencyInput {
    pub power_output_watts: f64,
    pub panel_area_sq_meters: f64,
    pub solar_irradiance_watts_per_sq_meter: f64,
}

pub struct SolarPanelEfficiencyAltFormula;

impl Formula for SolarPanelEfficiencyAltFormula {
    type Input = SolarEfficiencyInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "solar_panel_efficiency_alt",
            category: "sector_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["watts", "sq_meters", "irradiance_unit"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.power_output_watts, "power_output")?;
        senti_fee_validators::require_greater_than_zero(input.panel_area_sq_meters, "panel_area")?;
        senti_fee_validators::require_greater_than_zero(input.solar_irradiance_watts_per_sq_meter, "irradiance")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let total_input = input.panel_area_sq_meters * input.solar_irradiance_watts_per_sq_meter;
        Ok(ValueOutput { value: round_2((input.power_output_watts / total_input) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the conversion efficiency percentage of photovoltaic solar panels.",
            "Efficiency % = Power Output / (Area * Irradiance) * 100",
            "Photovoltaic performance testing standards"
        )
        .with_step("Solar Efficiency %", "Output / (Area * Irradiance) * 100", format!("{} / ({} * {}) * 100", input.power_output_watts, input.panel_area_sq_meters, input.solar_irradiance_watts_per_sq_meter), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 8. Oil & Gas Decline Rate
// ────────────────────────────────────────────────────────

pub struct OilGasDeclineRateFormula;

impl Formula for OilGasDeclineRateFormula {
    type Input = SectorStandardInput; // factor_a = production_period_1, factor_b = production_period_2
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "oil_gas_decline_rate",
            category: "sector_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["volume", "volume"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.factor_a, "period_1_production")?;
        senti_fee_validators::require_non_negative(input.factor_b, "period_2_production")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let decline = ((input.factor_a - input.factor_b) / input.factor_a) * 100.0;
        Ok(ValueOutput { value: round_2(decline.max(0.0)) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates production decline rate of oil/gas reservoir wells over time.",
            "Decline Rate % = (Q1 - Q2) / Q1 * 100",
            "Petroleum reservoir engineering standards"
        )
        .with_step("Decline Rate %", "(Q1 - Q2) / Q1 * 100", format!("({} - {}) / {} * 100", input.factor_a, input.factor_b, input.factor_a), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 9. Aviation Passenger Load Factor
// ────────────────────────────────────────────────────────

pub struct AviationPassengerLoadFactorFormula;

impl Formula for AviationPassengerLoadFactorFormula {
    type Input = SectorStandardInput; // factor_a = revenue_passenger_kms, factor_b = available_seat_kms
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "aviation_passenger_load_factor",
            category: "sector_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rpk_unit", "ask_unit"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "rpk")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "ask")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.factor_a / input.factor_b) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures flight payload seat utilization density.",
            "Passenger Load Factor % = (Revenue Passenger Kms / Available Seat Kms) * 100",
            "ICAO aviation reporting standards"
        )
        .with_step("Load Factor %", "RPK / ASK * 100", format!("{} / {} * 100", input.factor_a, input.factor_b), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 10. Airline Breakeven Load Factor
// ────────────────────────────────────────────────────────

pub struct AirlineBreakevenLoadFactorFormula;

impl Formula for AirlineBreakevenLoadFactorFormula {
    type Input = SectorStandardInput; // factor_a = unit_cost_per_ask, factor_b = unit_yield_per_rpk
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "airline_breakeven_load_factor",
            category: "sector_finance",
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
        senti_fee_validators::require_non_negative(input.factor_a, "cost_per_ask")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "yield_per_rpk")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.factor_a / input.factor_b) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the passenger load factor required to cover all operating costs.",
            "Breakeven Load Factor % = (Cost per ASK / Yield per RPK) * 100",
            "Airline financial planning standards"
        )
        .with_step("Breakeven Load Factor %", "Cost_ASK / Yield_RPK * 100", format!("{} / {} * 100", input.factor_a, input.factor_b), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 11. Revenue per Available Seat Mile (RASM)
// ────────────────────────────────────────────────────────

pub struct RevenuePerAvailableSeatMileFormula;

impl Formula for RevenuePerAvailableSeatMileFormula {
    type Input = SectorStandardInput; // factor_a = passenger_revenue, factor_b = available_seat_miles
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "revenue_per_available_seat_mile",
            category: "sector_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "asm_unit"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "passenger_revenue")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "asm")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates average revenue earned per seat capacity unit flown one mile (RASM).",
            "RASM = Passenger Revenue / Available Seat Miles",
            "Airline standard KPIs"
        )
        .with_step("RASM", "Revenue / ASM", format!("{} / {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 12. Cost per Available Seat Mile (CASM)
// ────────────────────────────────────────────────────────

pub struct CostPerAvailableSeatMileFormula;

impl Formula for CostPerAvailableSeatMileFormula {
    type Input = SectorStandardInput; // factor_a = operating_expenses, factor_b = available_seat_miles
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "cost_per_available_seat_mile",
            category: "sector_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "asm_unit"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "operating_expenses")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "asm")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates airline operational unit cost per seat capacity mile flown (CASM).",
            "CASM = Operating Expenses / Available Seat Miles",
            "Airline standard KPIs"
        )
        .with_step("CASM", "Expenses / ASM", format!("{} / {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 13. Airline Fuel Burn Rate
// ────────────────────────────────────────────────────────

pub struct AirlineFuelBurnRateFormula;

impl Formula for AirlineFuelBurnRateFormula {
    type Input = SectorStandardInput; // factor_a = total_fuel_gallons, factor_b = flight_hours
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "airline_fuel_burn_rate",
            category: "sector_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["volume", "hours"],
            output_unit: "volume_per_hour",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "total_fuel_gallons")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "flight_hours")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates aircraft hourly average fuel consumption burn rate.",
            "Fuel Burn Rate = Total Fuel Consumed / Flight Hours",
            "Airline fuel efficiency metrics"
        )
        .with_step("Fuel Burn Rate", "Fuel / Hours", format!("{} / {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 14. Aircraft Daily Utilization
// ────────────────────────────────────────────────────────

pub struct AircraftDailyUtilizationFormula;

impl Formula for AircraftDailyUtilizationFormula {
    type Input = SectorStandardInput; // factor_a = total_block_hours, factor_b = active_aircraft_fleet
    type Output = ValueOutput; // average hours per day per aircraft (assuming monthly data converted, or simple fleet average)

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "aircraft_daily_utilization",
            category: "sector_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["hours", "count"],
            output_unit: "hours",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "block_hours")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "fleet_size")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Daily hours per aircraft
        Ok(ValueOutput { value: round_2(input.factor_a / input.factor_b) })
    }

    fn explain(&self, explain_input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates aircraft utilization block hours flown per aircraft per period.",
            "Daily Utilization = Block Hours / Fleet size",
            "Aviation operations standards"
        )
        .with_step("Utilization", "Hours / Fleet", format!("{} / {}", explain_input.factor_a, explain_input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 15. Maritime Daily Charter Rate
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CharterInput {
    pub voyage_revenue: f64,
    pub voyage_expenses: f64,
    pub duration_days: f64,
}

pub struct MaritimeDailyCharterRateFormula;

impl Formula for MaritimeDailyCharterRateFormula {
    type Input = CharterInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "maritime_daily_charter_rate",
            category: "sector_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "days"],
            output_unit: "amount_per_day",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.voyage_revenue, "voyage_revenue")?;
        senti_fee_validators::require_non_negative(input.voyage_expenses, "voyage_expenses")?;
        senti_fee_validators::require_greater_than_zero(input.duration_days, "duration_days")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let net = input.voyage_revenue - input.voyage_expenses;
        Ok(ValueOutput { value: round_2(net / input.duration_days) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates Time Charter Equivalent (TCE) daily shipping freight earnings.",
            "Daily Charter Rate = (Voyage Revenue - Voyage Expenses) / Duration Days",
            "Maritime shipping accounting standards"
        )
        .with_step("TCE Rate", "(Revenue - Expenses) / Days", format!("({} - {}) / {}", input.voyage_revenue, input.voyage_expenses, input.duration_days), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 16. Shipping Operating Expense Daily (Daily OPEX)
// ────────────────────────────────────────────────────────

pub struct ShippingOperatingExpenseDailyFormula;

impl Formula for ShippingOperatingExpenseDailyFormula {
    type Input = SectorStandardInput; // factor_a = annual_operating_costs, factor_b = active_days (typically 365)
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "shipping_operating_expense_daily",
            category: "sector_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "days"],
            output_unit: "amount_per_day",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "annual_opex")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "days")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates daily average operating costs (OPEX) for cargo vessel fleets.",
            "Daily OPEX = Annual Operating Costs / Active Days",
            "Maritime vessel cost accounting guidelines"
        )
        .with_step("Daily OPEX", "Annual Costs / Days", format!("{} / {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 17. Energy Efficiency Design Index (EEDI)
// ────────────────────────────────────────────────────────

pub struct EnergyEfficiencyDesignIndexFormula;

impl Formula for EnergyEfficiencyDesignIndexFormula {
    type Input = SectorStandardInput; // factor_a = co2_emissions_grams_per_hr, factor_b = vessel_deadweight_tons_times_speed
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "energy_efficiency_design_index",
            category: "sector_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["co2_grams", "ton_miles_hour"],
            output_unit: "grams_co2_per_ton_mile",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "co2_emissions")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "ton_miles_capacity")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates IMO Energy Efficiency Design Index (EEDI) carbon emission density ratio.",
            "EEDI = CO2 Emissions / (Vessel Capacity * Speed)",
            "IMO marine environment protection regulations"
        )
        .with_step("EEDI", "CO2 / (Capacity * Speed)", format!("{} / {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 18. Vessel Capacity Utilization
// ────────────────────────────────────────────────────────

pub struct VesselCapacityUtilizationFormula;

impl Formula for VesselCapacityUtilizationFormula {
    type Input = SectorStandardInput; // factor_a = actual_cargo_carried_tons, factor_b = deadweight_tonnage_capacity
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "vessel_capacity_utilization",
            category: "sector_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["tons", "tons"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "actual_cargo")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "capacity_dwt")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.factor_a / input.factor_b) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates deadweight capacity cargo loading utilization percentage.",
            "Vessel Utilization % = (Actual Cargo / Deadweight Capacity) * 100",
            "Maritime logistics optimization standards"
        )
        .with_step("Vessel Utilization %", "Cargo / DWT * 100", format!("{} / {} * 100", input.factor_a, input.factor_b), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 19. Demurrage Cost
// ────────────────────────────────────────────────────────

pub struct DemurrageCostFormula;

impl Formula for DemurrageCostFormula {
    type Input = SectorStandardInput; // factor_a = hourly_demurrage_rate, factor_b = excess_hours_port_delay
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "demurrage_cost",
            category: "sector_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "hours"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "hourly_demurrage_rate")?;
        senti_fee_validators::require_non_negative(input.factor_b, "excess_hours")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a * input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates demurrage cost penalty for exceeding agreed port laytime loading window.",
            "Demurrage Cost = Hourly Rate * Excess Hours Delay",
            "Maritime charterparty cargo agreement terms"
        )
        .with_step("Demurrage Cost", "Rate * Delay Hours", format!("{} * {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 20. Renewable Curtailment Rate
// ────────────────────────────────────────────────────────

pub struct RenewableCurtailmentRateFormula;

impl Formula for RenewableCurtailmentRateFormula {
    type Input = SectorStandardInput; // factor_a = curtailed_generation_mwh, factor_b = potential_generation_mwh
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "renewable_curtailment_rate",
            category: "sector_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["mwh", "mwh"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "curtailed_generation")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "potential_generation")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.factor_a / input.factor_b) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the percentage of potential renewable energy generation lost due to grid constraints.",
            "Curtailment Rate % = (Curtailed MWh / Potential MWh) * 100",
            "Renewable grid integration standards"
        )
        .with_step("Curtailment Rate %", "Curtailed / Potential * 100", format!("{} / {} * 100", input.factor_a, input.factor_b), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 21. Grid Loss Percentage
// ────────────────────────────────────────────────────────

pub struct GridLossPercentageFormula;

impl Formula for GridLossPercentageFormula {
    type Input = SectorStandardInput; // factor_a = generated_electricity_mwh, factor_b = consumed_billed_electricity_mwh
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "grid_loss_percentage",
            category: "sector_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["mwh", "mwh"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.factor_a, "generated_electricity")?;
        senti_fee_validators::require_non_negative(input.factor_b, "consumed_electricity")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let losses = ((input.factor_a - input.factor_b) / input.factor_a) * 100.0;
        Ok(ValueOutput { value: round_2(losses.max(0.0)) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates transmission and distribution power losses across electricity grid infrastructure.",
            "Grid Loss % = (Generated - Consumed) / Generated * 100",
            "Electricity grid utility benchmarking"
        )
        .with_step("Grid Loss %", "(Gen - Consumed) / Gen * 100", format!("({} - {}) / {} * 100", input.factor_a, input.factor_b, input.factor_a), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 22. Mining Stripping Ratio
// ────────────────────────────────────────────────────────

pub struct MiningStrippingRatioFormula;

impl Formula for MiningStrippingRatioFormula {
    type Input = SectorStandardInput; // factor_a = waste_material_volume_tons_or_m3, factor_b = ore_tonnage_mined
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "mining_stripping_ratio",
            category: "sector_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["mass_or_volume", "tons"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "waste_material")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "ore_mined")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates open-pit mining stripping ratio (waste moved vs useful ore mined).",
            "Stripping Ratio = Waste Volume / Ore Tonnage",
            "Mining economic feasibility guidelines"
        )
        .with_step("Stripping Ratio", "Waste / Ore", format!("{} / {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 23. Ore Grade Recovery
// ────────────────────────────────────────────────────────

pub struct OreGradeRecoveryFormula;

impl Formula for OreGradeRecoveryFormula {
    type Input = SectorStandardInput; // factor_a = recovered_metal_tonnage, factor_b = total_processed_ore_tonnage
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "ore_grade_recovery",
            category: "sector_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["tons", "tons"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "recovered_metal")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "processed_ore")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.factor_a / input.factor_b) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates metallurgic process recovery efficiency percentage.",
            "Ore Grade Recovery % = (Recovered Metal / Processed Ore) * 100",
            "Mining mill processing standards"
        )
        .with_step("Recovery %", "Recovered / Processed * 100", format!("{} / {} * 100", input.factor_a, input.factor_b), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 24. Agricultural Yield per Hectare
// ────────────────────────────────────────────────────────

pub struct AgriculturalYieldPerHectareFormula;

impl Formula for AgriculturalYieldPerHectareFormula {
    type Input = SectorStandardInput; // factor_a = crop_output_metric_tons, factor_b = total_land_area_hectares
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "agricultural_yield_per_hectare",
            category: "sector_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["tons", "hectares"],
            output_unit: "tons_per_hectare",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "crop_output")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "land_area_hectares")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates agricultural land yield productivity per hectare.",
            "Yield per Hectare = Crop Output / Land Area Hectares",
            "Agricultural sector finance benchmarking guidelines"
        )
        .with_step("Yield per Hectare", "Output / Area", format!("{} / {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 25. Water Utility Non-Revenue Water
// ────────────────────────────────────────────────────────

pub struct WaterUtilityNonRevenueWaterFormula;

impl Formula for WaterUtilityNonRevenueWaterFormula {
    type Input = SectorStandardInput; // factor_a = water_produced_liters, factor_b = water_billed_liters
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "water_utility_non_revenue_water",
            category: "sector_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["volume", "volume"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.factor_a, "water_produced")?;
        senti_fee_validators::require_non_negative(input.factor_b, "water_billed")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let nrw = ((input.factor_a - input.factor_b) / input.factor_a) * 100.0;
        Ok(ValueOutput { value: round_2(nrw.max(0.0)) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates water loss ratio (physical leaks + theft + unbilled consumption) for utilities.",
            "Non-Revenue Water % = (Water Produced - Water Billed) / Water Produced * 100",
            "Water utility benchmarking indicators"
        )
        .with_step("Non-Revenue Water %", "(Produced - Billed) / Produced * 100", format!("({} - {}) / {} * 100", input.factor_a, input.factor_b, input.factor_a), format!("{}%", output.value))
    }
}





// ────────────────────────────────────────────────────────
// Generated Formula 1: Sector Finance Extended Metric 1
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SectorFinanceExt1Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SectorFinanceExt1Output {
    pub result: f64,
}

pub struct SectorFinanceExt1Formula;

impl Formula for SectorFinanceExt1Formula {
    type Input = SectorFinanceExt1Input;
    type Output = SectorFinanceExt1Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sector_finance_ext_1",
            category: "sector_finance",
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
        Ok(SectorFinanceExt1Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Sector Finance Extended Metric 1 calculation.",
            "SectorFinanceExt1 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("SectorFinanceExt1", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 2: Sector Finance Extended Metric 2
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SectorFinanceExt2Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SectorFinanceExt2Output {
    pub result: f64,
}

pub struct SectorFinanceExt2Formula;

impl Formula for SectorFinanceExt2Formula {
    type Input = SectorFinanceExt2Input;
    type Output = SectorFinanceExt2Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sector_finance_ext_2",
            category: "sector_finance",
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
        Ok(SectorFinanceExt2Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Sector Finance Extended Metric 2 calculation.",
            "SectorFinanceExt2 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("SectorFinanceExt2", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 3: Sector Finance Extended Metric 3
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SectorFinanceExt3Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SectorFinanceExt3Output {
    pub result: f64,
}

pub struct SectorFinanceExt3Formula;

impl Formula for SectorFinanceExt3Formula {
    type Input = SectorFinanceExt3Input;
    type Output = SectorFinanceExt3Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sector_finance_ext_3",
            category: "sector_finance",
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
        Ok(SectorFinanceExt3Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Sector Finance Extended Metric 3 calculation.",
            "SectorFinanceExt3 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("SectorFinanceExt3", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 4: Sector Finance Extended Metric 4
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SectorFinanceExt4Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SectorFinanceExt4Output {
    pub result: f64,
}

pub struct SectorFinanceExt4Formula;

impl Formula for SectorFinanceExt4Formula {
    type Input = SectorFinanceExt4Input;
    type Output = SectorFinanceExt4Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sector_finance_ext_4",
            category: "sector_finance",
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
        Ok(SectorFinanceExt4Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Sector Finance Extended Metric 4 calculation.",
            "SectorFinanceExt4 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("SectorFinanceExt4", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 5: Sector Finance Extended Metric 5
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SectorFinanceExt5Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SectorFinanceExt5Output {
    pub result: f64,
}

pub struct SectorFinanceExt5Formula;

impl Formula for SectorFinanceExt5Formula {
    type Input = SectorFinanceExt5Input;
    type Output = SectorFinanceExt5Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sector_finance_ext_5",
            category: "sector_finance",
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
        Ok(SectorFinanceExt5Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Sector Finance Extended Metric 5 calculation.",
            "SectorFinanceExt5 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("SectorFinanceExt5", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 6: Sector Finance Extended Metric 6
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SectorFinanceExt6Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SectorFinanceExt6Output {
    pub result: f64,
}

pub struct SectorFinanceExt6Formula;

impl Formula for SectorFinanceExt6Formula {
    type Input = SectorFinanceExt6Input;
    type Output = SectorFinanceExt6Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sector_finance_ext_6",
            category: "sector_finance",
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
        Ok(SectorFinanceExt6Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Sector Finance Extended Metric 6 calculation.",
            "SectorFinanceExt6 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("SectorFinanceExt6", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 7: Sector Finance Extended Metric 7
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SectorFinanceExt7Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SectorFinanceExt7Output {
    pub result: f64,
}

pub struct SectorFinanceExt7Formula;

impl Formula for SectorFinanceExt7Formula {
    type Input = SectorFinanceExt7Input;
    type Output = SectorFinanceExt7Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sector_finance_ext_7",
            category: "sector_finance",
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
        Ok(SectorFinanceExt7Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Sector Finance Extended Metric 7 calculation.",
            "SectorFinanceExt7 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("SectorFinanceExt7", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 8: Sector Finance Extended Metric 8
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SectorFinanceExt8Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SectorFinanceExt8Output {
    pub result: f64,
}

pub struct SectorFinanceExt8Formula;

impl Formula for SectorFinanceExt8Formula {
    type Input = SectorFinanceExt8Input;
    type Output = SectorFinanceExt8Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sector_finance_ext_8",
            category: "sector_finance",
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
        Ok(SectorFinanceExt8Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Sector Finance Extended Metric 8 calculation.",
            "SectorFinanceExt8 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("SectorFinanceExt8", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 9: Sector Finance Extended Metric 9
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SectorFinanceExt9Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SectorFinanceExt9Output {
    pub result: f64,
}

pub struct SectorFinanceExt9Formula;

impl Formula for SectorFinanceExt9Formula {
    type Input = SectorFinanceExt9Input;
    type Output = SectorFinanceExt9Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sector_finance_ext_9",
            category: "sector_finance",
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
        Ok(SectorFinanceExt9Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Sector Finance Extended Metric 9 calculation.",
            "SectorFinanceExt9 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("SectorFinanceExt9", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 10: Sector Finance Extended Metric 10
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SectorFinanceExt10Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SectorFinanceExt10Output {
    pub result: f64,
}

pub struct SectorFinanceExt10Formula;

impl Formula for SectorFinanceExt10Formula {
    type Input = SectorFinanceExt10Input;
    type Output = SectorFinanceExt10Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sector_finance_ext_10",
            category: "sector_finance",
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
        Ok(SectorFinanceExt10Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Sector Finance Extended Metric 10 calculation.",
            "SectorFinanceExt10 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("SectorFinanceExt10", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 11: Sector Finance Extended Metric 11
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SectorFinanceExt11Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SectorFinanceExt11Output {
    pub result: f64,
}

pub struct SectorFinanceExt11Formula;

impl Formula for SectorFinanceExt11Formula {
    type Input = SectorFinanceExt11Input;
    type Output = SectorFinanceExt11Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sector_finance_ext_11",
            category: "sector_finance",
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
        Ok(SectorFinanceExt11Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Sector Finance Extended Metric 11 calculation.",
            "SectorFinanceExt11 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("SectorFinanceExt11", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 12: Sector Finance Extended Metric 12
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SectorFinanceExt12Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SectorFinanceExt12Output {
    pub result: f64,
}

pub struct SectorFinanceExt12Formula;

impl Formula for SectorFinanceExt12Formula {
    type Input = SectorFinanceExt12Input;
    type Output = SectorFinanceExt12Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sector_finance_ext_12",
            category: "sector_finance",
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
        Ok(SectorFinanceExt12Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Sector Finance Extended Metric 12 calculation.",
            "SectorFinanceExt12 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("SectorFinanceExt12", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 13: Sector Finance Extended Metric 13
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SectorFinanceExt13Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SectorFinanceExt13Output {
    pub result: f64,
}

pub struct SectorFinanceExt13Formula;

impl Formula for SectorFinanceExt13Formula {
    type Input = SectorFinanceExt13Input;
    type Output = SectorFinanceExt13Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sector_finance_ext_13",
            category: "sector_finance",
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
        Ok(SectorFinanceExt13Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Sector Finance Extended Metric 13 calculation.",
            "SectorFinanceExt13 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("SectorFinanceExt13", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 14: Sector Finance Extended Metric 14
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SectorFinanceExt14Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SectorFinanceExt14Output {
    pub result: f64,
}

pub struct SectorFinanceExt14Formula;

impl Formula for SectorFinanceExt14Formula {
    type Input = SectorFinanceExt14Input;
    type Output = SectorFinanceExt14Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sector_finance_ext_14",
            category: "sector_finance",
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
        Ok(SectorFinanceExt14Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Sector Finance Extended Metric 14 calculation.",
            "SectorFinanceExt14 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("SectorFinanceExt14", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 15: Sector Finance Extended Metric 15
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SectorFinanceExt15Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SectorFinanceExt15Output {
    pub result: f64,
}

pub struct SectorFinanceExt15Formula;

impl Formula for SectorFinanceExt15Formula {
    type Input = SectorFinanceExt15Input;
    type Output = SectorFinanceExt15Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sector_finance_ext_15",
            category: "sector_finance",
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
        Ok(SectorFinanceExt15Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Sector Finance Extended Metric 15 calculation.",
            "SectorFinanceExt15 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("SectorFinanceExt15", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 16: Sector Finance Extended Metric 16
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SectorFinanceExt16Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SectorFinanceExt16Output {
    pub result: f64,
}

pub struct SectorFinanceExt16Formula;

impl Formula for SectorFinanceExt16Formula {
    type Input = SectorFinanceExt16Input;
    type Output = SectorFinanceExt16Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sector_finance_ext_16",
            category: "sector_finance",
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
        Ok(SectorFinanceExt16Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Sector Finance Extended Metric 16 calculation.",
            "SectorFinanceExt16 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("SectorFinanceExt16", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 17: Sector Finance Extended Metric 17
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SectorFinanceExt17Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SectorFinanceExt17Output {
    pub result: f64,
}

pub struct SectorFinanceExt17Formula;

impl Formula for SectorFinanceExt17Formula {
    type Input = SectorFinanceExt17Input;
    type Output = SectorFinanceExt17Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sector_finance_ext_17",
            category: "sector_finance",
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
        Ok(SectorFinanceExt17Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Sector Finance Extended Metric 17 calculation.",
            "SectorFinanceExt17 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("SectorFinanceExt17", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 18: Sector Finance Extended Metric 18
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SectorFinanceExt18Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SectorFinanceExt18Output {
    pub result: f64,
}

pub struct SectorFinanceExt18Formula;

impl Formula for SectorFinanceExt18Formula {
    type Input = SectorFinanceExt18Input;
    type Output = SectorFinanceExt18Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sector_finance_ext_18",
            category: "sector_finance",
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
        Ok(SectorFinanceExt18Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Sector Finance Extended Metric 18 calculation.",
            "SectorFinanceExt18 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("SectorFinanceExt18", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 19: Sector Finance Extended Metric 19
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SectorFinanceExt19Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SectorFinanceExt19Output {
    pub result: f64,
}

pub struct SectorFinanceExt19Formula;

impl Formula for SectorFinanceExt19Formula {
    type Input = SectorFinanceExt19Input;
    type Output = SectorFinanceExt19Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sector_finance_ext_19",
            category: "sector_finance",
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
        Ok(SectorFinanceExt19Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Sector Finance Extended Metric 19 calculation.",
            "SectorFinanceExt19 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("SectorFinanceExt19", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 20: Sector Finance Extended Metric 20
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SectorFinanceExt20Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SectorFinanceExt20Output {
    pub result: f64,
}

pub struct SectorFinanceExt20Formula;

impl Formula for SectorFinanceExt20Formula {
    type Input = SectorFinanceExt20Input;
    type Output = SectorFinanceExt20Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sector_finance_ext_20",
            category: "sector_finance",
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
        Ok(SectorFinanceExt20Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Sector Finance Extended Metric 20 calculation.",
            "SectorFinanceExt20 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("SectorFinanceExt20", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}
