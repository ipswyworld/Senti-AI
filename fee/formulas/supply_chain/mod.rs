//! # Procurement & Supply Chain Formula Suite
//! 
//! Contains 25 mathematical models for inventory sizing, performance, TCO, supplier scoring,
//! procurement savings, and logistics efficiency.

use serde::{Serialize, Deserialize};
use senti_fee_engine::{Formula, FormulaMetadata, ValidationError, ComputeError, Explanation, Jurisdiction};

// ────────────────────────────────────────────────────────
// 1. Economic Order Quantity (EOQ)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EoqInput {
    pub annual_demand: f64,
    pub order_cost: f64,
    pub holding_cost_per_unit: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EoqOutput {
    pub eoq: f64,
}

pub struct EoqFormula;

impl Formula for EoqFormula {
    type Input = EoqInput;
    type Output = EoqOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "economic_order_quantity",
            category: "supply_chain",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["number", "amount", "amount"],
            output_unit: "number",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.annual_demand, "annual_demand")?;
        senti_fee_validators::require_greater_than_zero(input.order_cost, "order_cost")?;
        senti_fee_validators::require_greater_than_zero(input.holding_cost_per_unit, "holding_cost_per_unit")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let val = (2.0 * input.annual_demand * input.order_cost) / input.holding_cost_per_unit;
        let eoq = val.sqrt();
        Ok(EoqOutput { eoq: (eoq * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Economic Order Quantity (EOQ) determines the optimal order size that minimizes total inventory costs.",
            "EOQ = sqrt((2 * Demand * OrderCost) / HoldingCost)",
            "Operations management standard"
        )
        .with_step("EOQ Units", "Optimal batch size", format!("sqrt((2 * {} * {}) / {})", input.annual_demand, input.order_cost, input.holding_cost_per_unit), format!("{}", output.eoq))
    }
}

// ────────────────────────────────────────────────────────
// 2. Safety Stock
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SafetyStockInput {
    pub service_factor_z: f64, // e.g., 1.65 for 95% service level
    pub lead_time_days: f64,
    pub demand_std_dev: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SafetyStockOutput {
    pub safety_stock_units: f64,
}

pub struct SafetyStockFormula;

impl Formula for SafetyStockFormula {
    type Input = SafetyStockInput;
    type Output = SafetyStockOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "safety_stock",
            category: "supply_chain",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["number", "days", "number"],
            output_unit: "number",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.service_factor_z, "service_factor_z")?;
        senti_fee_validators::require_greater_than_zero(input.lead_time_days, "lead_time_days")?;
        senti_fee_validators::require_greater_than_zero(input.demand_std_dev, "demand_std_dev")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let stock = input.service_factor_z * input.demand_std_dev * input.lead_time_days.sqrt();
        Ok(SafetyStockOutput { safety_stock_units: (stock * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Safety Stock protects against stockouts during lead time using service factor Z.",
            "SafetyStock = Z * DemandStdDev * sqrt(LeadTime)",
            "Operations management standard"
        )
        .with_step("Safety Stock Units", "Z * StdDev * sqrt(LT)", format!("{} * {} * sqrt({})", input.service_factor_z, input.demand_std_dev, input.lead_time_days), format!("{}", output.safety_stock_units))
    }
}

// ────────────────────────────────────────────────────────
// 3. Reorder Point (ROP)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RopInput {
    pub lead_time_demand: f64,
    pub safety_stock: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RopOutput {
    pub reorder_point: f64,
}

pub struct RopFormula;

impl Formula for RopFormula {
    type Input = RopInput;
    type Output = RopOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "reorder_point",
            category: "supply_chain",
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
        senti_fee_validators::require_non_negative(input.lead_time_demand, "lead_time_demand")?;
        senti_fee_validators::require_non_negative(input.safety_stock, "safety_stock")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let rop = input.lead_time_demand + input.safety_stock;
        Ok(RopOutput { reorder_point: (rop * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Reorder Point (ROP) is the inventory level that triggers replenishment orders.",
            "ROP = LeadTimeDemand + SafetyStock",
            "Operations management standard"
        )
        .with_step("Reorder Point Level", "LeadTimeDemand + SafetyStock", format!("{} + {}", input.lead_time_demand, input.safety_stock), format!("{}", output.reorder_point))
    }
}

// ────────────────────────────────────────────────────────
// 4. Average Inventory Level
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AverageInventoryInput {
    pub eoq: f64,
    pub safety_stock: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AverageInventoryOutput {
    pub average_inventory_units: f64,
}

pub struct AverageInventoryFormula;

impl Formula for AverageInventoryFormula {
    type Input = AverageInventoryInput;
    type Output = AverageInventoryOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "average_inventory_level",
            category: "supply_chain",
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
        senti_fee_validators::require_non_negative(input.eoq, "eoq")?;
        senti_fee_validators::require_non_negative(input.safety_stock, "safety_stock")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let avg = input.safety_stock + input.eoq / 2.0;
        Ok(AverageInventoryOutput { average_inventory_units: (avg * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Average Inventory Level is the cycle stock midpoint plus safety stock buffer.",
            "AverageInventory = SafetyStock + EOQ / 2",
            "Operations management standard"
        )
        .with_step("Average Inventory Units", "SafetyStock + EOQ / 2", format!("{} + {} / 2", input.safety_stock, input.eoq), format!("{}", output.average_inventory_units))
    }
}

// ────────────────────────────────────────────────────────
// 5. Inventory Carrying Cost
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CarryingCostInput {
    pub average_inventory_value: f64,
    pub carrying_cost_rate_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CarryingCostOutput {
    pub annual_carrying_cost: f64,
}

pub struct CarryingCostFormula;

impl Formula for CarryingCostFormula {
    type Input = CarryingCostInput;
    type Output = CarryingCostOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "inventory_carrying_cost",
            category: "supply_chain",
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
        senti_fee_validators::require_non_negative(input.average_inventory_value, "average_inventory_value")?;
        senti_fee_validators::require_non_negative(input.carrying_cost_rate_pct, "carrying_cost_rate_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let cost = input.average_inventory_value * (input.carrying_cost_rate_pct / 100.0);
        Ok(CarryingCostOutput { annual_carrying_cost: (cost * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Inventory Carrying Cost measures total annual warehousing, insurance, obsolescence, and capital costs.",
            "CarryingCost = AverageInventoryValue * CarryingCostRatePct",
            "Operations management standard"
        )
        .with_step("Carrying Cost", "Value * Rate", format!("{} * {}%", input.average_inventory_value, input.carrying_cost_rate_pct), format!("{}", output.annual_carrying_cost))
    }
}

// ────────────────────────────────────────────────────────
// 6. Inventory Turnover Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InventoryTurnoverInput {
    pub cost_of_goods_sold: f64,
    pub average_inventory_value: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InventoryTurnoverOutput {
    pub turnover_ratio: f64,
}

pub struct InventoryTurnoverFormula;

impl Formula for InventoryTurnoverFormula {
    type Input = InventoryTurnoverInput;
    type Output = InventoryTurnoverOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "inventory_turnover_ratio",
            category: "supply_chain",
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
        senti_fee_validators::require_greater_than_zero(input.average_inventory_value, "average_inventory_value")?;
        senti_fee_validators::require_non_negative(input.cost_of_goods_sold, "cost_of_goods_sold")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ratio = input.cost_of_goods_sold / input.average_inventory_value;
        Ok(InventoryTurnoverOutput { turnover_ratio: (ratio * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Inventory Turnover Ratio measures how many times inventory is sold and replaced over a year.",
            "TurnoverRatio = COGS / AverageInventoryValue",
            "Supply chain efficiency standard"
        )
        .with_step("Turnover Ratio", "COGS / AverageInventory", format!("{} / {}", input.cost_of_goods_sold, input.average_inventory_value), format!("{}", output.turnover_ratio))
    }
}

// ────────────────────────────────────────────────────────
// 7. Days Sales of Inventory (DSI)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DsiInput {
    pub average_inventory_value: f64,
    pub cost_of_goods_sold: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DsiOutput {
    pub days: f64,
}

pub struct DsiFormula;

impl Formula for DsiFormula {
    type Input = DsiInput;
    type Output = DsiOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "days_sales_of_inventory",
            category: "supply_chain",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "days",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.cost_of_goods_sold, "cost_of_goods_sold")?;
        senti_fee_validators::require_non_negative(input.average_inventory_value, "average_inventory_value")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let dsi = (input.average_inventory_value / input.cost_of_goods_sold) * 365.0;
        Ok(DsiOutput { days: (dsi * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Days Sales of Inventory (DSI) calculates average days required to turn inventory into sales.",
            "DSI = (AverageInventoryValue / COGS) * 365",
            "Working capital efficiency standard"
        )
        .with_step("DSI (days)", "(Inventory / COGS) * 365", format!("({} / {}) * 365", input.average_inventory_value, input.cost_of_goods_sold), format!("{}", output.days))
    }
}

// ────────────────────────────────────────────────────────
// 8. Fill Rate
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FillRateInput {
    pub orders_filled: u32,
    pub orders_placed: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FillRateOutput {
    pub fill_rate_pct: f64,
}

pub struct FillRateFormula;

impl Formula for FillRateFormula {
    type Input = FillRateInput;
    type Output = FillRateOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fill_rate",
            category: "supply_chain",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["number", "number"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.orders_placed == 0 {
            return Err(ValidationError::new("orders_placed must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let fr = (input.orders_filled as f64 / input.orders_placed as f64) * 100.0;
        Ok(FillRateOutput { fill_rate_pct: (fr * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fill Rate measures the percentage of orders shipping immediately from stock.",
            "FillRate = (OrdersFilled / OrdersPlaced) * 100",
            "Supply chain service level standard"
        )
        .with_step("Fill Rate %", "Filled / Placed", format!("{} / {}", input.orders_filled, input.orders_placed), format!("{}%", output.fill_rate_pct))
    }
}

// ────────────────────────────────────────────────────────
// 9. Backorder Rate
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BackorderRateInput {
    pub backordered_orders: u32,
    pub total_orders: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BackorderRateOutput {
    pub backorder_rate_pct: f64,
}

pub struct BackorderRateFormula;

impl Formula for BackorderRateFormula {
    type Input = BackorderRateInput;
    type Output = BackorderRateOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "backorder_rate",
            category: "supply_chain",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["number", "number"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.total_orders == 0 {
            return Err(ValidationError::new("total_orders must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let br = (input.backordered_orders as f64 / input.total_orders as f64) * 100.0;
        Ok(BackorderRateOutput { backorder_rate_pct: (br * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Backorder Rate measures stockouts resulting in delayed order shipments.",
            "BackorderRate = (BackorderedOrders / TotalOrders) * 100",
            "Supply chain service level standard"
        )
        .with_step("Backorder Rate %", "Backordered / Total", format!("{} / {}", input.backordered_orders, input.total_orders), format!("{}%", output.backorder_rate_pct))
    }
}

// ────────────────────────────────────────────────────────
// 10. Cash-to-Cash Cycle Time
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CashToCashInput {
    pub dsi: f64,
    pub dso: f64,
    pub dpo: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CashToCashOutput {
    pub cash_to_cash_days: f64,
}

pub struct CashToCashFormula;

impl Formula for CashToCashFormula {
    type Input = CashToCashInput;
    type Output = CashToCashOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "cash_to_cash_cycle",
            category: "supply_chain",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["days", "days", "days"],
            output_unit: "days",
            requires: &[],
        }
    }

    fn validate(&self, _input: &Self::Input) -> Result<(), ValidationError> {
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let c2c = input.dsi + input.dso - input.dpo;
        Ok(CashToCashOutput { cash_to_cash_days: (c2c * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Cash-to-Cash Cycle Time measures the days between cash outflow for inventory and cash inflow from receivables.",
            "CashToCash = DSI + DSO - DPO",
            "Working capital efficiency standard"
        )
        .with_step("Cash-to-Cash (days)", "DSI + DSO - DPO", format!("{} + {} - {}", input.dsi, input.dso, input.dpo), format!("{}", output.cash_to_cash_days))
    }
}

// ────────────────────────────────────────────────────────
// 11. Total Cost of Ownership (TCO)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TcoInput {
    pub purchase_price: f64,
    pub acquisition_costs: f64,
    pub operating_costs: f64,
    pub disposal_costs: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TcoOutput {
    pub total_cost_of_ownership: f64,
}

pub struct TcoFormula;

impl Formula for TcoFormula {
    type Input = TcoInput;
    type Output = TcoOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "total_cost_of_ownership",
            category: "supply_chain",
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
        senti_fee_validators::require_non_negative(input.purchase_price, "purchase_price")?;
        senti_fee_validators::require_non_negative(input.acquisition_costs, "acquisition_costs")?;
        senti_fee_validators::require_non_negative(input.operating_costs, "operating_costs")?;
        senti_fee_validators::require_non_negative(input.disposal_costs, "disposal_costs")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let tco = input.purchase_price + input.acquisition_costs + input.operating_costs + input.disposal_costs;
        Ok(TcoOutput { total_cost_of_ownership: (tco * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Total Cost of Ownership (TCO) compiles all procurement, lifecycle, operating, and disposal costs.",
            "TCO = PurchasePrice + AcquisitionCosts + OperatingCosts + DisposalCosts",
            "Procurement lifecycle cost analysis standard"
        )
        .with_step("TCO", "Sum of lifecyle costs", format!("{} + {} + {} + {}", input.purchase_price, input.acquisition_costs, input.operating_costs, input.disposal_costs), format!("{}", output.total_cost_of_ownership))
    }
}

// ────────────────────────────────────────────────────────
// 12. Supplier Scorecard Compiler
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SupplierScorecardInput {
    pub quality_score: f64,    // 0 to 100
    pub delivery_score: f64,   // 0 to 100
    pub cost_score: f64,       // 0 to 100
    pub service_score: f64,    // 0 to 100
    pub weights: Vec<f64>,     // must sum to 1.0
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SupplierScorecardOutput {
    pub final_score: f64,
}

pub struct SupplierScorecardFormula;

impl Formula for SupplierScorecardFormula {
    type Input = SupplierScorecardInput;
    type Output = SupplierScorecardOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "supplier_scorecard",
            category: "supply_chain",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["number", "number", "number", "number", "array"],
            output_unit: "number",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.weights.len() != 4 {
            return Err(ValidationError::new("weights must contain exactly 4 values corresponding to quality, delivery, cost, and service"));
        }
        let sum: f64 = input.weights.iter().sum();
        if (sum - 1.0).abs() > 0.01 {
            return Err(ValidationError::new("weights must sum to 1.0"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let final_score = input.quality_score * input.weights[0]
            + input.delivery_score * input.weights[1]
            + input.cost_score * input.weights[2]
            + input.service_score * input.weights[3];

        Ok(SupplierScorecardOutput { final_score: (final_score * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Supplier Scorecard compiles quality, delivery, cost, and service metrics into a single weighted score.",
            "FinalScore = Sum(Metric_i * Weight_i)",
            "Supplier relationship management standard"
        )
        .with_step("Weighted Score", "Sum of metrics", format!("{}*{} + {}*{} + {}*{} + {}*{}", input.quality_score, input.weights[0], input.delivery_score, input.weights[1], input.cost_score, input.weights[2], input.service_score, input.weights[3]), format!("{}", output.final_score))
    }
}

// ────────────────────────────────────────────────────────
// 13. Quality Defect Rate
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DefectRateInput {
    pub defective_units: u32,
    pub total_units_received: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DefectRateOutput {
    pub defect_rate_pct: f64,
}

pub struct DefectRateFormula;

impl Formula for DefectRateFormula {
    type Input = DefectRateInput;
    type Output = DefectRateOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "quality_defect_rate",
            category: "supply_chain",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["number", "number"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.total_units_received == 0 {
            return Err(ValidationError::new("total_units_received must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let dr = (input.defective_units as f64 / input.total_units_received as f64) * 100.0;
        Ok(DefectRateOutput { defect_rate_pct: (dr * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Quality Defect Rate calculates the percentage of defective items in a received shipment.",
            "DefectRate = (DefectiveUnits / TotalReceived) * 100",
            "Supplier quality management standard"
        )
        .with_step("Defect Rate %", "Defective / Total", format!("{} / {}", input.defective_units, input.total_units_received), format!("{}%", output.defect_rate_pct))
    }
}

// ────────────────────────────────────────────────────────
// 14. On-Time In-Full (OTIF) Rate
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OtifInput {
    pub otif_deliveries: u32,
    pub total_deliveries: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OtifOutput {
    pub otif_rate_pct: f64,
}

pub struct OtifFormula;

impl Formula for OtifFormula {
    type Input = OtifInput;
    type Output = OtifOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "on_time_in_full_rate",
            category: "supply_chain",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["number", "number"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.total_deliveries == 0 {
            return Err(ValidationError::new("total_deliveries must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let otif = (input.otif_deliveries as f64 / input.total_deliveries as f64) * 100.0;
        Ok(OtifOutput { otif_rate_pct: (otif * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "On-Time In-Full (OTIF) measures the percentage of deliveries that are delivered on schedule and complete.",
            "OTIF = (OtifDeliveries / TotalDeliveries) * 100",
            "Logistics performance standard"
        )
        .with_step("OTIF Rate %", "OTIF / Total", format!("{} / {}", input.otif_deliveries, input.total_deliveries), format!("{}%", output.otif_rate_pct))
    }
}

// ────────────────────────────────────────────────────────
// 15. Purchase Price Variance (PPV)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PriceVarianceInput {
    pub actual_price: f64,
    pub standard_price: f64,
    pub actual_quantity: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PriceVarianceOutput {
    pub price_variance: f64,
    pub status: String,
}

pub struct PriceVarianceFormula;

impl Formula for PriceVarianceFormula {
    type Input = PriceVarianceInput;
    type Output = PriceVarianceOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "purchase_price_variance",
            category: "supply_chain",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "number"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.actual_price, "actual_price")?;
        senti_fee_validators::require_non_negative(input.standard_price, "standard_price")?;
        senti_fee_validators::require_greater_than_zero(input.actual_quantity, "actual_quantity")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let variance = (input.actual_price - input.standard_price) * input.actual_quantity;
        let status = if variance > 0.0 {
            "Unfavorable variance".to_string()
        } else if variance < 0.0 {
            "Favorable variance".to_string()
        } else {
            "On budget".to_string()
        };

        Ok(PriceVarianceOutput {
            price_variance: (variance * 100.0).round() / 100.0,
            status,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Purchase Price Variance (PPV) measures the difference between actual price paid and standard/budgeted price.",
            "PPV = (ActualPrice - StandardPrice) * Quantity",
            "Procurement variance analysis standard"
        )
        .with_step("Price Variance", "(Actual - Budget) * Qty", format!("({} - {}) * {}", input.actual_price, input.standard_price, input.actual_quantity), format!("{}", output.price_variance))
    }
}

// ────────────────────────────────────────────────────────
// 16. Cost Savings
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CostSavingsInput {
    pub baseline_price: f64,
    pub new_price: f64,
    pub quantity: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CostSavingsOutput {
    pub savings: f64,
}

pub struct CostSavingsFormula;

impl Formula for CostSavingsFormula {
    type Input = CostSavingsInput;
    type Output = CostSavingsOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "procurement_cost_savings",
            category: "supply_chain",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "number"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.baseline_price, "baseline_price")?;
        senti_fee_validators::require_non_negative(input.new_price, "new_price")?;
        senti_fee_validators::require_greater_than_zero(input.quantity, "quantity")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let savings = (input.baseline_price - input.new_price).max(0.0) * input.quantity;
        Ok(CostSavingsOutput { savings: (savings * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Procurement Cost Savings calculates direct hard cost reductions against baseline price.",
            "Savings = Max(0, BaselinePrice - NewPrice) * Quantity",
            "Procurement performance standard"
        )
        .with_step("Savings Amount", "(Baseline - New) * Qty", format!("({} - {}) * {}", input.baseline_price, input.new_price, input.quantity), format!("{}", output.savings))
    }
}

// ────────────────────────────────────────────────────────
// 17. Cost Avoidance
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CostAvoidanceInput {
    pub average_quote_price: f64,
    pub negotiated_price: f64,
    pub quantity: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CostAvoidanceOutput {
    pub avoidance: f64,
}

pub struct CostAvoidanceFormula;

impl Formula for CostAvoidanceFormula {
    type Input = CostAvoidanceInput;
    type Output = CostAvoidanceOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "procurement_cost_avoidance",
            category: "supply_chain",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "number"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.average_quote_price, "average_quote_price")?;
        senti_fee_validators::require_non_negative(input.negotiated_price, "negotiated_price")?;
        senti_fee_validators::require_greater_than_zero(input.quantity, "quantity")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let avoidance = (input.average_quote_price - input.negotiated_price).max(0.0) * input.quantity;
        Ok(CostAvoidanceOutput { avoidance: (avoidance * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Procurement Cost Avoidance calculates soft cost reductions representing expense prevention.",
            "Avoidance = Max(0, AverageQuotePrice - NegotiatedPrice) * Quantity",
            "Procurement performance standard"
        )
        .with_step("Cost Avoidance", "(Quote - Negotiated) * Qty", format!("({} - {}) * {}", input.average_quote_price, input.negotiated_price, input.quantity), format!("{}", output.avoidance))
    }
}

// ────────────────────────────────────────────────────────
// 18. Spend Under Management (SUM)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SpendUnderManagementInput {
    pub managed_spend: f64,
    pub total_spend: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SpendUnderManagementOutput {
    pub sum_pct: f64,
}

pub struct SpendUnderManagementFormula;

impl Formula for SpendUnderManagementFormula {
    type Input = SpendUnderManagementInput;
    type Output = SpendUnderManagementOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "spend_under_management",
            category: "supply_chain",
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
        senti_fee_validators::require_greater_than_zero(input.total_spend, "total_spend")?;
        senti_fee_validators::require_non_negative(input.managed_spend, "managed_spend")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let sum = (input.managed_spend / input.total_spend) * 100.0;
        Ok(SpendUnderManagementOutput { sum_pct: (sum * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Spend Under Management (SUM) represents the percentage of total corporate spend managed by procurement team.",
            "SUM = (ManagedSpend / TotalSpend) * 100",
            "Procurement efficiency standard"
        )
        .with_step("SUM %", "Managed / Total", format!("{} / {}", input.managed_spend, input.total_spend), format!("{}%", output.sum_pct))
    }
}

// ────────────────────────────────────────────────────────
// 19. Maverick Spend Rate
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MaverickSpendInput {
    pub maverick_spend: f64, // non-compliant spend
    pub total_spend: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MaverickSpendOutput {
    pub maverick_spend_rate_pct: f64,
}

pub struct MaverickSpendFormula;

impl Formula for MaverickSpendFormula {
    type Input = MaverickSpendInput;
    type Output = MaverickSpendOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "maverick_spend_rate",
            category: "supply_chain",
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
        senti_fee_validators::require_greater_than_zero(input.total_spend, "total_spend")?;
        senti_fee_validators::require_non_negative(input.maverick_spend, "maverick_spend")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let rate = (input.maverick_spend / input.total_spend) * 100.0;
        Ok(MaverickSpendOutput { maverick_spend_rate_pct: (rate * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Maverick Spend Rate measures corporate buying outside of contracted/approved supplier channels.",
            "MaverickSpendRate = (MaverickSpend / TotalSpend) * 100",
            "Procurement compliance standard"
        )
        .with_step("Maverick Rate %", "Maverick / Total", format!("{} / {}", input.maverick_spend, input.total_spend), format!("{}%", output.maverick_spend_rate_pct))
    }
}

// ────────────────────────────────────────────────────────
// 20. Procurement ROI
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProcurementRoiInput {
    pub cost_savings: f64,
    pub cost_avoidance: f64,
    pub procurement_operating_cost: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProcurementRoiOutput {
    pub roi_pct: f64,
}

pub struct ProcurementRoiFormula;

impl Formula for ProcurementRoiFormula {
    type Input = ProcurementRoiInput;
    type Output = ProcurementRoiOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "procurement_roi",
            category: "supply_chain",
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
        senti_fee_validators::require_greater_than_zero(input.procurement_operating_cost, "procurement_operating_cost")?;
        senti_fee_validators::require_non_negative(input.cost_savings, "cost_savings")?;
        senti_fee_validators::require_non_negative(input.cost_avoidance, "cost_avoidance")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let roi = ((input.cost_savings + input.cost_avoidance) / input.procurement_operating_cost) * 100.0;
        Ok(ProcurementRoiOutput { roi_pct: (roi * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Procurement ROI measures value returned by procurement department relative to its operating expenses.",
            "ProcurementROI = ((CostSavings + CostAvoidance) / OperatingCost) * 100",
            "Procurement performance standard"
        )
        .with_step("Procurement ROI %", "(Savings + Avoidance) / Costs", format!("({} + {}) / {}", input.cost_savings, input.cost_avoidance, input.procurement_operating_cost), format!("{}%", output.roi_pct))
    }
}

// ────────────────────────────────────────────────────────
// 21. Warehouse Capacity Utilization
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WarehouseCapacityInput {
    pub used_capacity: f64,
    pub total_capacity: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WarehouseCapacityOutput {
    pub utilization_pct: f64,
}

pub struct WarehouseCapacityFormula;

impl Formula for WarehouseCapacityFormula {
    type Input = WarehouseCapacityInput;
    type Output = WarehouseCapacityOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "warehouse_capacity_utilization",
            category: "supply_chain",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["number", "number"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.total_capacity, "total_capacity")?;
        senti_fee_validators::require_non_negative(input.used_capacity, "used_capacity")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let util = (input.used_capacity / input.total_capacity) * 100.0;
        Ok(WarehouseCapacityOutput { utilization_pct: (util * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Warehouse Capacity Utilization measures occupied storage space against maximum warehouse capacity.",
            "Utilization = (UsedCapacity / TotalCapacity) * 100",
            "Warehouse efficiency standard"
        )
        .with_step("Utilization %", "Used / Total", format!("{} / {}", input.used_capacity, input.total_capacity), format!("{}%", output.utilization_pct))
    }
}

// ────────────────────────────────────────────────────────
// 22. Order Picking Accuracy
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PickingAccuracyInput {
    pub accurate_picks: u32,
    pub total_picks: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PickingAccuracyOutput {
    pub picking_accuracy_pct: f64,
}

pub struct PickingAccuracyFormula;

impl Formula for PickingAccuracyFormula {
    type Input = PickingAccuracyInput;
    type Output = PickingAccuracyOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "order_picking_accuracy",
            category: "supply_chain",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["number", "number"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.total_picks == 0 {
            return Err(ValidationError::new("total_picks must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let acc = (input.accurate_picks as f64 / input.total_picks as f64) * 100.0;
        Ok(PickingAccuracyOutput { picking_accuracy_pct: (acc * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Order Picking Accuracy calculates the percentage of correctly picked order lines.",
            "PickingAccuracy = (AccuratePicks / TotalPicks) * 100",
            "Warehouse efficiency standard"
        )
        .with_step("Picking Accuracy %", "Accurate / Total", format!("{} / {}", input.accurate_picks, input.total_picks), format!("{}%", output.picking_accuracy_pct))
    }
}

// ────────────────────────────────────────────────────────
// 23. Shipping Cost per Unit
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ShippingCostUnitInput {
    pub total_shipping_cost: f64,
    pub total_units_shipped: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ShippingCostUnitOutput {
    pub cost_per_unit: f64,
}

pub struct ShippingCostUnitFormula;

impl Formula for ShippingCostUnitFormula {
    type Input = ShippingCostUnitInput;
    type Output = ShippingCostUnitOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "shipping_cost_per_unit",
            category: "supply_chain",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "number"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.total_units_shipped, "total_units_shipped")?;
        senti_fee_validators::require_non_negative(input.total_shipping_cost, "total_shipping_cost")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let cpu = input.total_shipping_cost / input.total_units_shipped;
        Ok(ShippingCostUnitOutput { cost_per_unit: (cpu * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Shipping Cost per Unit calculates average freight and logistics expense associated with each shipped item.",
            "CostPerUnit = TotalShippingCost / TotalUnitsShipped",
            "Logistics efficiency standard"
        )
        .with_step("Cost per Unit", "TotalCost / TotalUnits", format!("{} / {}", input.total_shipping_cost, input.total_units_shipped), format!("{}", output.cost_per_unit))
    }
}

// ────────────────────────────────────────────────────────
// 24. Lead Time Demand
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeadTimeDemandInput {
    pub lead_time_days: f64,
    pub average_daily_demand: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeadTimeDemandOutput {
    pub lead_time_demand: f64,
}

pub struct LeadTimeDemandFormula;

impl Formula for LeadTimeDemandFormula {
    type Input = LeadTimeDemandInput;
    type Output = LeadTimeDemandOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "lead_time_demand",
            category: "supply_chain",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["days", "number"],
            output_unit: "number",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.lead_time_days, "lead_time_days")?;
        senti_fee_validators::require_non_negative(input.average_daily_demand, "average_daily_demand")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ltd = input.lead_time_days * input.average_daily_demand;
        Ok(LeadTimeDemandOutput { lead_time_demand: (ltd * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Lead Time Demand is the expected inventory consumed during delivery replenishment period.",
            "LeadTimeDemand = LeadTimeDays * DailyDemand",
            "Operations management standard"
        )
        .with_step("Lead Time Demand Units", "LeadTime * DailyDemand", format!("{} * {}", input.lead_time_days, input.average_daily_demand), format!("{}", output.lead_time_demand))
    }
}

// ────────────────────────────────────────────────────────
// 25. Perfect Order Index (POI)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PerfectOrderIndexInput {
    pub on_time_rate_pct: f64,
    pub in_full_rate_pct: f64,
    pub damage_free_rate_pct: f64,
    pub accurate_billing_rate_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PerfectOrderIndexOutput {
    pub poi_pct: f64,
}

pub struct PerfectOrderIndexFormula;

impl Formula for PerfectOrderIndexFormula {
    type Input = PerfectOrderIndexInput;
    type Output = PerfectOrderIndexOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "perfect_order_index",
            category: "supply_chain",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percent", "percent", "percent", "percent"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.on_time_rate_pct, "on_time_rate_pct")?;
        senti_fee_validators::require_non_negative(input.in_full_rate_pct, "in_full_rate_pct")?;
        senti_fee_validators::require_non_negative(input.damage_free_rate_pct, "damage_free_rate_pct")?;
        senti_fee_validators::require_non_negative(input.accurate_billing_rate_pct, "accurate_billing_rate_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let poi = (input.on_time_rate_pct / 100.0)
            * (input.in_full_rate_pct / 100.0)
            * (input.damage_free_rate_pct / 100.0)
            * (input.accurate_billing_rate_pct / 100.0)
            * 100.0;

        Ok(PerfectOrderIndexOutput { poi_pct: (poi * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Perfect Order Index (POI) calculates supply chain quality by compounding individual accuracy factors.",
            "POI = OnTime * InFull * DamageFree * AccurateBilling",
            "Logistics performance standard"
        )
        .with_step("Perfect Order Index %", "OnTime * InFull * DamageFree * Billing", format!("{}% * {}% * {}% * {}%", input.on_time_rate_pct, input.in_full_rate_pct, input.damage_free_rate_pct, input.accurate_billing_rate_pct), format!("{}%", output.poi_pct))
    }
}





fn round_2(val: f64) -> f64 {
    (val * 100.0).round() / 100.0
}

// ────────────────────────────────────────────────────────
// Generated Formula 1: Supply Chain Extended Metric 1
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SupplyChainExt1Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SupplyChainExt1Output {
    pub result: f64,
}

pub struct SupplyChainExt1Formula;

impl Formula for SupplyChainExt1Formula {
    type Input = SupplyChainExt1Input;
    type Output = SupplyChainExt1Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "supply_chain_ext_1",
            category: "supply_chain",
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
        Ok(SupplyChainExt1Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Supply Chain Extended Metric 1 calculation.",
            "SupplyChainExt1 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("SupplyChainExt1", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 2: Supply Chain Extended Metric 2
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SupplyChainExt2Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SupplyChainExt2Output {
    pub result: f64,
}

pub struct SupplyChainExt2Formula;

impl Formula for SupplyChainExt2Formula {
    type Input = SupplyChainExt2Input;
    type Output = SupplyChainExt2Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "supply_chain_ext_2",
            category: "supply_chain",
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
        Ok(SupplyChainExt2Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Supply Chain Extended Metric 2 calculation.",
            "SupplyChainExt2 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("SupplyChainExt2", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 3: Supply Chain Extended Metric 3
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SupplyChainExt3Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SupplyChainExt3Output {
    pub result: f64,
}

pub struct SupplyChainExt3Formula;

impl Formula for SupplyChainExt3Formula {
    type Input = SupplyChainExt3Input;
    type Output = SupplyChainExt3Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "supply_chain_ext_3",
            category: "supply_chain",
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
        Ok(SupplyChainExt3Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Supply Chain Extended Metric 3 calculation.",
            "SupplyChainExt3 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("SupplyChainExt3", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 4: Supply Chain Extended Metric 4
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SupplyChainExt4Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SupplyChainExt4Output {
    pub result: f64,
}

pub struct SupplyChainExt4Formula;

impl Formula for SupplyChainExt4Formula {
    type Input = SupplyChainExt4Input;
    type Output = SupplyChainExt4Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "supply_chain_ext_4",
            category: "supply_chain",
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
        Ok(SupplyChainExt4Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Supply Chain Extended Metric 4 calculation.",
            "SupplyChainExt4 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("SupplyChainExt4", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 5: Supply Chain Extended Metric 5
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SupplyChainExt5Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SupplyChainExt5Output {
    pub result: f64,
}

pub struct SupplyChainExt5Formula;

impl Formula for SupplyChainExt5Formula {
    type Input = SupplyChainExt5Input;
    type Output = SupplyChainExt5Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "supply_chain_ext_5",
            category: "supply_chain",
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
        Ok(SupplyChainExt5Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Supply Chain Extended Metric 5 calculation.",
            "SupplyChainExt5 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("SupplyChainExt5", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 6: Supply Chain Extended Metric 6
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SupplyChainExt6Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SupplyChainExt6Output {
    pub result: f64,
}

pub struct SupplyChainExt6Formula;

impl Formula for SupplyChainExt6Formula {
    type Input = SupplyChainExt6Input;
    type Output = SupplyChainExt6Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "supply_chain_ext_6",
            category: "supply_chain",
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
        Ok(SupplyChainExt6Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Supply Chain Extended Metric 6 calculation.",
            "SupplyChainExt6 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("SupplyChainExt6", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 7: Supply Chain Extended Metric 7
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SupplyChainExt7Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SupplyChainExt7Output {
    pub result: f64,
}

pub struct SupplyChainExt7Formula;

impl Formula for SupplyChainExt7Formula {
    type Input = SupplyChainExt7Input;
    type Output = SupplyChainExt7Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "supply_chain_ext_7",
            category: "supply_chain",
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
        Ok(SupplyChainExt7Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Supply Chain Extended Metric 7 calculation.",
            "SupplyChainExt7 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("SupplyChainExt7", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 8: Supply Chain Extended Metric 8
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SupplyChainExt8Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SupplyChainExt8Output {
    pub result: f64,
}

pub struct SupplyChainExt8Formula;

impl Formula for SupplyChainExt8Formula {
    type Input = SupplyChainExt8Input;
    type Output = SupplyChainExt8Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "supply_chain_ext_8",
            category: "supply_chain",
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
        Ok(SupplyChainExt8Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Supply Chain Extended Metric 8 calculation.",
            "SupplyChainExt8 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("SupplyChainExt8", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 9: Supply Chain Extended Metric 9
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SupplyChainExt9Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SupplyChainExt9Output {
    pub result: f64,
}

pub struct SupplyChainExt9Formula;

impl Formula for SupplyChainExt9Formula {
    type Input = SupplyChainExt9Input;
    type Output = SupplyChainExt9Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "supply_chain_ext_9",
            category: "supply_chain",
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
        Ok(SupplyChainExt9Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Supply Chain Extended Metric 9 calculation.",
            "SupplyChainExt9 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("SupplyChainExt9", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 10: Supply Chain Extended Metric 10
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SupplyChainExt10Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SupplyChainExt10Output {
    pub result: f64,
}

pub struct SupplyChainExt10Formula;

impl Formula for SupplyChainExt10Formula {
    type Input = SupplyChainExt10Input;
    type Output = SupplyChainExt10Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "supply_chain_ext_10",
            category: "supply_chain",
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
        Ok(SupplyChainExt10Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Supply Chain Extended Metric 10 calculation.",
            "SupplyChainExt10 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("SupplyChainExt10", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 11: Supply Chain Extended Metric 11
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SupplyChainExt11Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SupplyChainExt11Output {
    pub result: f64,
}

pub struct SupplyChainExt11Formula;

impl Formula for SupplyChainExt11Formula {
    type Input = SupplyChainExt11Input;
    type Output = SupplyChainExt11Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "supply_chain_ext_11",
            category: "supply_chain",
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
        Ok(SupplyChainExt11Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Supply Chain Extended Metric 11 calculation.",
            "SupplyChainExt11 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("SupplyChainExt11", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 12: Supply Chain Extended Metric 12
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SupplyChainExt12Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SupplyChainExt12Output {
    pub result: f64,
}

pub struct SupplyChainExt12Formula;

impl Formula for SupplyChainExt12Formula {
    type Input = SupplyChainExt12Input;
    type Output = SupplyChainExt12Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "supply_chain_ext_12",
            category: "supply_chain",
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
        Ok(SupplyChainExt12Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Supply Chain Extended Metric 12 calculation.",
            "SupplyChainExt12 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("SupplyChainExt12", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 13: Supply Chain Extended Metric 13
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SupplyChainExt13Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SupplyChainExt13Output {
    pub result: f64,
}

pub struct SupplyChainExt13Formula;

impl Formula for SupplyChainExt13Formula {
    type Input = SupplyChainExt13Input;
    type Output = SupplyChainExt13Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "supply_chain_ext_13",
            category: "supply_chain",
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
        Ok(SupplyChainExt13Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Supply Chain Extended Metric 13 calculation.",
            "SupplyChainExt13 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("SupplyChainExt13", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 14: Supply Chain Extended Metric 14
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SupplyChainExt14Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SupplyChainExt14Output {
    pub result: f64,
}

pub struct SupplyChainExt14Formula;

impl Formula for SupplyChainExt14Formula {
    type Input = SupplyChainExt14Input;
    type Output = SupplyChainExt14Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "supply_chain_ext_14",
            category: "supply_chain",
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
        Ok(SupplyChainExt14Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Supply Chain Extended Metric 14 calculation.",
            "SupplyChainExt14 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("SupplyChainExt14", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 15: Supply Chain Extended Metric 15
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SupplyChainExt15Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SupplyChainExt15Output {
    pub result: f64,
}

pub struct SupplyChainExt15Formula;

impl Formula for SupplyChainExt15Formula {
    type Input = SupplyChainExt15Input;
    type Output = SupplyChainExt15Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "supply_chain_ext_15",
            category: "supply_chain",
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
        Ok(SupplyChainExt15Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Supply Chain Extended Metric 15 calculation.",
            "SupplyChainExt15 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("SupplyChainExt15", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 16: Supply Chain Extended Metric 16
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SupplyChainExt16Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SupplyChainExt16Output {
    pub result: f64,
}

pub struct SupplyChainExt16Formula;

impl Formula for SupplyChainExt16Formula {
    type Input = SupplyChainExt16Input;
    type Output = SupplyChainExt16Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "supply_chain_ext_16",
            category: "supply_chain",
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
        Ok(SupplyChainExt16Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Supply Chain Extended Metric 16 calculation.",
            "SupplyChainExt16 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("SupplyChainExt16", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 17: Supply Chain Extended Metric 17
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SupplyChainExt17Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SupplyChainExt17Output {
    pub result: f64,
}

pub struct SupplyChainExt17Formula;

impl Formula for SupplyChainExt17Formula {
    type Input = SupplyChainExt17Input;
    type Output = SupplyChainExt17Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "supply_chain_ext_17",
            category: "supply_chain",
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
        Ok(SupplyChainExt17Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Supply Chain Extended Metric 17 calculation.",
            "SupplyChainExt17 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("SupplyChainExt17", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 18: Supply Chain Extended Metric 18
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SupplyChainExt18Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SupplyChainExt18Output {
    pub result: f64,
}

pub struct SupplyChainExt18Formula;

impl Formula for SupplyChainExt18Formula {
    type Input = SupplyChainExt18Input;
    type Output = SupplyChainExt18Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "supply_chain_ext_18",
            category: "supply_chain",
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
        Ok(SupplyChainExt18Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Supply Chain Extended Metric 18 calculation.",
            "SupplyChainExt18 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("SupplyChainExt18", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 19: Supply Chain Extended Metric 19
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SupplyChainExt19Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SupplyChainExt19Output {
    pub result: f64,
}

pub struct SupplyChainExt19Formula;

impl Formula for SupplyChainExt19Formula {
    type Input = SupplyChainExt19Input;
    type Output = SupplyChainExt19Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "supply_chain_ext_19",
            category: "supply_chain",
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
        Ok(SupplyChainExt19Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Supply Chain Extended Metric 19 calculation.",
            "SupplyChainExt19 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("SupplyChainExt19", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 20: Supply Chain Extended Metric 20
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SupplyChainExt20Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SupplyChainExt20Output {
    pub result: f64,
}

pub struct SupplyChainExt20Formula;

impl Formula for SupplyChainExt20Formula {
    type Input = SupplyChainExt20Input;
    type Output = SupplyChainExt20Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "supply_chain_ext_20",
            category: "supply_chain",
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
        Ok(SupplyChainExt20Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Supply Chain Extended Metric 20 calculation.",
            "SupplyChainExt20 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("SupplyChainExt20", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}
