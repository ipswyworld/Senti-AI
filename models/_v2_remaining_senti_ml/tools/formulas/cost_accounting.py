"""
Advanced Cost and Managerial Accounting
"""

def calc_direct_materials_variance(actual_quantity: float, actual_price: float, standard_quantity: float, standard_price: float) -> dict:
    price_variance = (actual_price - standard_price) * actual_quantity
    quantity_variance = (actual_quantity - standard_quantity) * standard_price
    total_variance = price_variance + quantity_variance
    return {
        "price_variance": round(price_variance, 2),
        "quantity_variance": round(quantity_variance, 2),
        "total_variance": round(total_variance, 2),
        "formatted": f" MATERIALS VARIANCE\nPrice Var: {price_variance:,.2f}\nQty Var: {quantity_variance:,.2f}\nTotal: {total_variance:,.2f}"
    }

def calc_direct_labor_variance(actual_hours: float, actual_rate: float, standard_hours: float, standard_rate: float) -> dict:
    rate_variance = (actual_rate - standard_rate) * actual_hours
    efficiency_variance = (actual_hours - standard_hours) * standard_rate
    total_variance = rate_variance + efficiency_variance
    return {
        "rate_variance": round(rate_variance, 2),
        "efficiency_variance": round(efficiency_variance, 2),
        "total_variance": round(total_variance, 2),
        "formatted": f" LABOR VARIANCE\nRate Var: {rate_variance:,.2f}\nEfficiency Var: {efficiency_variance:,.2f}\nTotal: {total_variance:,.2f}"
    }

def calc_overhead_variance_variable(actual_hours: float, actual_overhead: float, standard_hours: float, standard_overhead_rate: float) -> dict:
    spending_variance = actual_overhead - (actual_hours * standard_overhead_rate)
    efficiency_variance = (actual_hours - standard_hours) * standard_overhead_rate
    total_variance = spending_variance + efficiency_variance
    return {
        "spending_variance": round(spending_variance, 2),
        "efficiency_variance": round(efficiency_variance, 2),
        "total_variance": round(total_variance, 2),
        "formatted": f" VARIABLE OH VARIANCE\nSpending: {spending_variance:,.2f}\nEfficiency: {efficiency_variance:,.2f}\nTotal: {total_variance:,.2f}"
    }

def calc_cogs_fifo_periodic(inventory_units: list[float], unit_costs: list[float], units_sold: float) -> dict:
    """Estimates COGS using First-In, First-Out (Periodic)"""
    if len(inventory_units) != len(unit_costs): return {"error": "Mismatched inventory arrays"}
    cogs = 0
    remaining_to_sell = units_sold
    for units, cost in zip(inventory_units, unit_costs):
        if remaining_to_sell <= 0: break
        units_taken = min(units, remaining_to_sell)
        cogs += units_taken * cost
        remaining_to_sell -= units_taken
    return {"cogs_fifo": round(cogs, 2), "formatted": f" COGS (FIFO): {cogs:,.2f}"}

def calc_cogs_lifo_periodic(inventory_units: list[float], unit_costs: list[float], units_sold: float) -> dict:
    """Estimates COGS using Last-In, First-Out (Periodic)"""
    if len(inventory_units) != len(unit_costs): return {"error": "Mismatched inventory arrays"}
    cogs = 0
    remaining_to_sell = units_sold
    for units, cost in zip(reversed(inventory_units), reversed(unit_costs)):
        if remaining_to_sell <= 0: break
        units_taken = min(units, remaining_to_sell)
        cogs += units_taken * cost
        remaining_to_sell -= units_taken
    return {"cogs_lifo": round(cogs, 2), "formatted": f" COGS (LIFO): {cogs:,.2f}"}

def calc_cogs_weighted_average(inventory_units: list[float], unit_costs: list[float], units_sold: float) -> dict:
    if len(inventory_units) != len(unit_costs) or sum(inventory_units) == 0: return {"error": "Invalid inventory"}
    total_cost = sum(u * c for u, c in zip(inventory_units, unit_costs))
    total_units = sum(inventory_units)
    avg_cost = total_cost / total_units
    cogs = units_sold * avg_cost
    return {"cogs_wavg": round(cogs, 2), "average_unit_cost": round(avg_cost, 2), "formatted": f" COGS (W.Avg): {cogs:,.2f}"}

def calc_target_costing(target_selling_price: float, desired_profit_margin_pct: float) -> dict:
    target_cost = target_selling_price * (1 - desired_profit_margin_pct)
    return {"target_cost": round(target_cost, 2), "formatted": f" Target Cost: {target_cost:,.2f}"}

def calc_margin_of_safety(expected_sales: float, break_even_sales: float) -> dict:
    margin = expected_sales - break_even_sales
    margin_pct = (margin / expected_sales) * 100 if expected_sales > 0 else 0
    return {"margin_of_safety": round(margin, 2), "margin_of_safety_pct": round(margin_pct, 2), "formatted": f" Margin of Safety: {margin:,.2f} ({margin_pct:.1f}%)"}

def calc_degree_of_operating_leverage_cm(contribution_margin: float, net_operating_income: float) -> dict:
    if net_operating_income == 0: return {"dol": 0}
    dol = contribution_margin / net_operating_income
    return {"dol_cm": round(dol, 4), "formatted": f" DOL (CM Method): {dol:.2f}x"}
