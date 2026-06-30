"""
Advanced Econometrics, Inequality, and Macro-Statistical Models
"""
import math

def calc_gini_coefficient_simplified(cumulative_population_pcts: list[float], cumulative_wealth_pcts: list[float]) -> dict:
    """
    Simplified Gini calculation using trapezoidal approximation of the Lorenz curve.
    Inputs should be lists of percentages (0.0 to 1.0) sorted ascending.
    """
    if len(cumulative_population_pcts) != len(cumulative_wealth_pcts) or len(cumulative_population_pcts) < 2:
        return {"error": "Arrays must be equal length and >= 2"}
    
    area_under_lorenz = 0
    for i in range(1, len(cumulative_population_pcts)):
        width = cumulative_population_pcts[i] - cumulative_population_pcts[i-1]
        avg_height = (cumulative_wealth_pcts[i] + cumulative_wealth_pcts[i-1]) / 2
        area_under_lorenz += width * avg_height
        
    area_of_perfect_equality = 0.5 # Triangle under the 45-degree line
    gini = (area_of_perfect_equality - area_under_lorenz) / area_of_perfect_equality
    
    return {
        "gini_coefficient": round(gini, 4), 
        "formatted": f" Gini Coefficient: {gini:.4f} (0=Perfect Equality, 1=Absolute Inequality)"
    }

def calc_herfindahl_hirschman_index(market_shares_pct: list[float]) -> dict:
    """
    HHI measures market concentration and monopoly power.
    Input should be market shares as whole percentages (e.g., 50 for 50%).
    Max value is 10,000 (pure monopoly).
    """
    if sum(market_shares_pct) > 101: # Allowing slight rounding error margin
        return {"error": "Market shares cannot sum to more than 100%"}
    
    hhi = sum(share ** 2 for share in market_shares_pct)
    
    if hhi < 1500: status = "Competitive"
    elif hhi < 2500: status = "Moderately Concentrated"
    else: status = "Highly Concentrated (Monopolistic)"
        
    return {
        "hhi_score": round(hhi, 2),
        "market_status": status,
        "formatted": f" HHI Score: {hhi:,.0f} ({status})"
    }

def calc_price_elasticity_of_demand(initial_price: float, new_price: float, initial_quantity: float, new_quantity: float) -> dict:
    """Measures how sensitive demand is to a change in price."""
    if initial_price == 0 or initial_quantity == 0: return {"error": "Initial price/quantity cannot be zero"}
    
    pct_change_quantity = (new_quantity - initial_quantity) / initial_quantity
    pct_change_price = (new_price - initial_price) / initial_price
    
    if pct_change_price == 0: return {"elasticity": float('inf'), "formatted": " Perfect Elasticity"}
    
    elasticity = pct_change_quantity / pct_change_price
    abs_e = abs(elasticity)
    
    if abs_e > 1: status = "Elastic (Sensitive)"
    elif abs_e < 1: status = "Inelastic (Insensitive)"
    else: status = "Unitary Elastic"
        
    return {
        "ped": round(elasticity, 4),
        "interpretation": status,
        "formatted": f" Price Elasticity of Demand: {elasticity:.2f} ({status})"
    }

def calc_cross_price_elasticity(initial_price_y: float, new_price_y: float, initial_quantity_x: float, new_quantity_x: float) -> dict:
    """Measures demand sensitivity of Good X to a price change in Good Y."""
    if initial_price_y == 0 or initial_quantity_x == 0: return {"error": "Initial inputs cannot be zero"}
    
    pct_change_qty_x = (new_quantity_x - initial_quantity_x) / initial_quantity_x
    pct_change_price_y = (new_price_y - initial_price_y) / initial_price_y
    
    if pct_change_price_y == 0: return {"error": "Price change must not be zero"}
    
    xed = pct_change_qty_x / pct_change_price_y
    
    if xed > 0: relationship = "Substitutes"
    elif xed < 0: relationship = "Complements"
    else: relationship = "Unrelated"
        
    return {
        "xed": round(xed, 4),
        "relationship": relationship,
        "formatted": f" Cross-Price Elasticity: {xed:.2f} ({relationship})"
    }

def calc_income_elasticity_of_demand(initial_income: float, new_income: float, initial_quantity: float, new_quantity: float) -> dict:
    if initial_income == 0 or initial_quantity == 0: return {"error": "Initial inputs cannot be zero"}
    
    pct_change_qty = (new_quantity - initial_quantity) / initial_quantity
    pct_change_income = (new_income - initial_income) / initial_income
    
    if pct_change_income == 0: return {"error": "Income change must not be zero"}
    
    yed = pct_change_qty / pct_change_income
    
    if yed > 1: good_type = "Luxury Good"
    elif yed > 0: good_type = "Normal Good"
    else: good_type = "Inferior Good"
        
    return {
        "yed": round(yed, 4),
        "good_type": good_type,
        "formatted": f" Income Elasticity: {yed:.2f} ({good_type})"
    }

def calc_current_account_balance(exports_of_goods_services: float, imports_of_goods_services: float, net_primary_income: float, net_secondary_income: float) -> dict:
    """Macroeconomic balance of trade + income"""
    cab = (exports_of_goods_services - imports_of_goods_services) + net_primary_income + net_secondary_income
    status = "Surplus" if cab > 0 else "Deficit"
    return {
        "current_account_balance": round(cab, 2),
        "status": status,
        "formatted": f" Current Account: {cab:,.2f} ({status})"
    }

def calc_terms_of_trade_index(export_price_index: float, import_price_index: float) -> dict:
    """Measures purchasing power of a nation's exports relative to imports"""
    if import_price_index == 0: return {"error": "Import index cannot be zero"}
    tot = (export_price_index / import_price_index) * 100
    return {
        "terms_of_trade": round(tot, 2),
        "formatted": f" Terms of Trade Index: {tot:.2f}"
    }

def calc_labor_productivity(total_real_gdp: float, total_labor_hours: float) -> dict:
    if total_labor_hours <= 0: return {"error": "Labor hours must be > 0"}
    productivity = total_real_gdp / total_labor_hours
    return {
        "productivity_per_hour": round(productivity, 2),
        "formatted": f" Labor Productivity: {productivity:,.2f} per hour"
    }

def calc_marginal_propensity_to_consume(change_in_consumption: float, change_in_disposable_income: float) -> dict:
    if change_in_disposable_income == 0: return {"error": "Income change cannot be zero"}
    mpc = change_in_consumption / change_in_disposable_income
    mps = 1 - mpc # Marginal Propensity to Save
    return {
        "mpc": round(mpc, 4),
        "mps": round(mps, 4),
        "formatted": f" MPC: {mpc:.2f} | MPS: {mps:.2f}"
    }
