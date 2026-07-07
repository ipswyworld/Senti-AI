"""
Deep Supply Chain and Logistics Finance
"""
import math

def calc_safety_stock(max_daily_usage: float, max_lead_time_days: float, avg_daily_usage: float, avg_lead_time_days: float) -> dict:
    safety_stock = (max_daily_usage * max_lead_time_days) - (avg_daily_usage * avg_lead_time_days)
    return {"safety_stock_units": round(safety_stock, 2), "formatted": f" Safety Stock: {safety_stock:,.0f} units"}

def calc_carrying_cost_of_inventory(inventory_value: float, storage_cost_pct: float, handling_cost_pct: float, obsolescence_cost_pct: float) -> dict:
    total_pct = storage_cost_pct + handling_cost_pct + obsolescence_cost_pct
    carrying_cost = inventory_value * total_pct
    return {"carrying_cost": round(carrying_cost, 2), "carrying_cost_pct": round(total_pct * 100, 2), "formatted": f" Inventory Carrying Cost: {carrying_cost:,.2f}"}

def calc_demurrage_detention_cost(days_delayed: int, free_days: int, daily_rate: float) -> dict:
    chargeable_days = max(0, days_delayed - free_days)
    cost = chargeable_days * daily_rate
    return {"demurrage_cost": round(cost, 2), "chargeable_days": chargeable_days, "formatted": f" Demurrage/Detention Cost: {cost:,.2f}"}

def calc_total_cost_of_ownership_procurement(purchase_price: float, acquisition_costs: float, usage_costs: float, end_of_life_costs: float) -> dict:
    tco = purchase_price + acquisition_costs + usage_costs + end_of_life_costs
    return {"tco": round(tco, 2), "formatted": f" Total Cost of Ownership (TCO): {tco:,.2f}"}

def calc_freight_density_class(weight_lbs: float, length_in: float, width_in: float, height_in: float) -> dict:
    cubic_inches = length_in * width_in * height_in
    cubic_feet = cubic_inches / 1728
    density = weight_lbs / cubic_feet if cubic_feet > 0 else 0
    return {"density_lbs_per_cu_ft": round(density, 2), "formatted": f" Freight Density: {density:.2f} lbs/cu.ft"}

def calc_order_cycle_time(delivery_date_timestamps: list[float], order_date_timestamps: list[float]) -> dict:
    if len(delivery_date_timestamps) != len(order_date_timestamps) or not delivery_date_timestamps:
        return {"error": "Invalid timestamp arrays"}
    times = [d - o for d, o in zip(delivery_date_timestamps, order_date_timestamps) if d > o]
    if not times: return {"avg_cycle_time_days": 0}
    avg_time = sum(times) / len(times)
    # Assuming timestamps are in days for this basic math
    return {"avg_cycle_time_days": round(avg_time, 2), "formatted": f" Avg Order Cycle Time: {avg_time:.2f} days"}
