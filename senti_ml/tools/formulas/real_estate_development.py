"""
Specialized Real Estate Development
"""

def calc_yield_on_cost(net_operating_income: float, total_development_cost: float) -> dict:
    yoc = net_operating_income / total_development_cost if total_development_cost > 0 else 0
    return {"yield_on_cost_pct": round(yoc * 100, 4), "formatted": f" Yield on Cost (YoC): {yoc*100:.2f}%"}

def calc_residual_land_value(gross_development_value: float, total_construction_costs: float, target_developer_profit: float, fees_and_taxes: float) -> dict:
    rlv = gross_development_value - total_construction_costs - target_developer_profit - fees_and_taxes
    return {"residual_land_value": round(rlv, 2), "formatted": f" Residual Land Value: {rlv:,.2f}"}

def calc_construction_interest_reserve(total_loan_amount: float, annual_interest_rate: float, construction_months: int, average_drawdown_pct: float = 0.5) -> dict:
    """Estimates interest reserve needed for a construction loan drawing down over time"""
    interest = total_loan_amount * average_drawdown_pct * (annual_interest_rate / 12) * construction_months
    return {"interest_reserve": round(interest, 2), "formatted": f" Construction Interest Reserve: {interest:,.2f}"}

def calc_mezzanine_debt_cost(senior_debt_rate: float, senior_debt_weight: float, target_wacc: float, equity_weight: float, cost_of_equity: float, mezz_weight: float) -> dict:
    if mezz_weight <= 0: return {"mezzanine_cost_pct": 0}
    mezz_cost = (target_wacc - (senior_debt_rate * senior_debt_weight) - (cost_of_equity * equity_weight)) / mezz_weight
    return {"mezzanine_cost_pct": round(mezz_cost * 100, 4), "formatted": f" Required Mezzanine Rate: {mezz_cost*100:.2f}%"}

def calc_equity_multiple_real_estate(total_cash_distributions: float, total_equity_invested: float) -> dict:
    em = total_cash_distributions / total_equity_invested if total_equity_invested > 0 else 0
    return {"equity_multiple": round(em, 2), "formatted": f" Real Estate Equity Multiple: {em:.2f}x"}

def calc_rent_roll_gross_potential(units: list[float], market_rent_per_unit: list[float]) -> dict:
    if len(units) != len(market_rent_per_unit): return {"error": "Mismatched arrays"}
    gpr = sum(u * r for u, r in zip(units, market_rent_per_unit))
    return {"gross_potential_rent": round(gpr, 2), "formatted": f" Gross Potential Rent (GPR): {gpr:,.2f}"}
