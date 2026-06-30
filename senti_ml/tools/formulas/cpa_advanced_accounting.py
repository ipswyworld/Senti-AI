"""
CPA and Advanced Management Accounting
(Based on KASNEB/ACCA/CPA Syllabuses)
"""

def calc_absorption_costing_unit_cost(direct_materials: float, direct_labor: float, variable_overhead: float, fixed_manufacturing_overhead: float, units_produced: float) -> dict:
    """GAAP/IFRS required method: Includes fixed manufacturing overhead in product cost."""
    if units_produced <= 0: return {"unit_cost": 0}
    fixed_oh_per_unit = fixed_manufacturing_overhead / units_produced
    unit_cost = direct_materials + direct_labor + variable_overhead + fixed_oh_per_unit
    return {"absorption_unit_cost": round(unit_cost, 2), "fixed_oh_absorbed_per_unit": round(fixed_oh_per_unit, 2), "formatted": f" Absorption Unit Cost: {unit_cost:,.2f}"}

def calc_marginal_costing_unit_cost(direct_materials: float, direct_labor: float, variable_overhead: float) -> dict:
    """Internal decision making method: Excludes fixed overheads."""
    unit_cost = direct_materials + direct_labor + variable_overhead
    return {"marginal_unit_cost": round(unit_cost, 2), "formatted": f" Marginal Unit Cost: {unit_cost:,.2f}"}

def calc_activity_based_costing_rate(total_activity_cost_pool: float, total_cost_driver_volume: float) -> dict:
    """ABC Costing: Calculates the allocation rate per activity driver"""
    if total_cost_driver_volume <= 0: return {"abc_rate": 0}
    rate = total_activity_cost_pool / total_cost_driver_volume
    return {"abc_rate": round(rate, 4), "formatted": f" ABC Allocation Rate: {rate:,.2f} per driver unit"}

def calc_transfer_pricing_minimum(variable_cost_per_unit: float, opportunity_cost_per_unit: float = 0) -> dict:
    """General rule for minimum transfer price between divisions"""
    min_price = variable_cost_per_unit + opportunity_cost_per_unit
    return {"minimum_transfer_price": round(min_price, 2), "formatted": f" Min Transfer Price: {min_price:,.2f}"}

def calc_residual_income(net_operating_income: float, average_operating_assets: float, minimum_required_rate_of_return: float) -> dict:
    """Performance evaluation metric often used instead of ROI"""
    capital_charge = average_operating_assets * minimum_required_rate_of_return
    ri = net_operating_income - capital_charge
    return {"residual_income": round(ri, 2), "capital_charge": round(capital_charge, 2), "formatted": f" Residual Income: {ri:,.2f}"}

def calc_sales_volume_variance(actual_quantity_sold: float, budgeted_quantity_sold: float, standard_contribution_margin_per_unit: float) -> dict:
    variance = (actual_quantity_sold - budgeted_quantity_sold) * standard_contribution_margin_per_unit
    status = "Favorable" if variance > 0 else "Adverse"
    return {"sales_volume_variance": round(variance, 2), "status": status, "formatted": f" Sales Volume Variance: {variance:,.2f} ({status})"}

def calc_sales_price_variance(actual_quantity_sold: float, actual_selling_price: float, standard_selling_price: float) -> dict:
    variance = (actual_selling_price - standard_selling_price) * actual_quantity_sold
    status = "Favorable" if variance > 0 else "Adverse"
    return {"sales_price_variance": round(variance, 2), "status": status, "formatted": f" Sales Price Variance: {variance:,.2f} ({status})"}

def calc_fixed_overhead_volume_variance(budgeted_fixed_overhead: float, fixed_overhead_applied_to_production: float) -> dict:
    """Measures capacity utilization"""
    variance = fixed_overhead_applied_to_production - budgeted_fixed_overhead
    status = "Favorable" if variance > 0 else "Adverse" # Over-absorbed is favorable
    return {"fixed_oh_volume_variance": round(variance, 2), "status": status, "formatted": f" Fixed OH Volume Variance: {variance:,.2f} ({status})"}

def calc_economic_order_quantity(annual_demand: float, ordering_cost_per_order: float, holding_cost_per_unit_per_year: float) -> dict:
    """EOQ Inventory Management Model"""
    import math
    if holding_cost_per_unit_per_year <= 0: return {"eoq": 0}
    eoq = math.sqrt((2 * annual_demand * ordering_cost_per_order) / holding_cost_per_unit_per_year)
    return {"economic_order_quantity": round(eoq, 0), "formatted": f" EOQ: {eoq:,.0f} units"}

def calc_reorder_point(daily_demand: float, lead_time_days: float, safety_stock: float = 0) -> dict:
    rop = (daily_demand * lead_time_days) + safety_stock
    return {"reorder_point": round(rop, 0), "formatted": f" Reorder Point: {rop:,.0f} units"}

def calc_wda_reducing_balance(asset_pool_value: float, wda_rate: float = 0.125) -> dict:
    """Written Down Allowance (Capital Allowances) - UK/Global Standard"""
    allowance = asset_pool_value * wda_rate
    carried_forward = asset_pool_value - allowance
    return {
        "wda_claim": round(allowance, 2),
        "tax_wdv_carried_forward": round(carried_forward, 2),
        "formatted": f" WDA Claim: {allowance:,.2f}\nWDV c/f: {carried_forward:,.2f}"
    }

def calc_equivalent_units_of_production_fifo(units_completed: float, ending_wip_units: float, ending_wip_completion_pct: float, beginning_wip_units: float, beginning_wip_completion_pct: float) -> dict:
    """Process Costing: FIFO Method"""
    started_and_completed = units_completed - beginning_wip_units
    beginning_wip_work_done_this_period = beginning_wip_units * (1 - beginning_wip_completion_pct)
    ending_wip_work_done_this_period = ending_wip_units * ending_wip_completion_pct
    eup = started_and_completed + beginning_wip_work_done_this_period + ending_wip_work_done_this_period
    return {"equivalent_units_fifo": round(eup, 2), "formatted": f" EUP (FIFO): {eup:,.2f} units"}

def calc_equivalent_units_of_production_wavg(units_completed: float, ending_wip_units: float, ending_wip_completion_pct: float) -> dict:
    """Process Costing: Weighted Average Method"""
    eup = units_completed + (ending_wip_units * ending_wip_completion_pct)
    return {"equivalent_units_wavg": round(eup, 2), "formatted": f" EUP (W.Avg): {eup:,.2f} units"}
