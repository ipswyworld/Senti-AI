"""
Business and Corporate Formulas
"""

def gross_margin(revenue: float, cost: float, currency: str = "KES") -> dict:
    profit = revenue - cost
    margin_pct = (profit / revenue * 100) if revenue else 0
    markup_pct = (profit / cost * 100) if cost else 0
    return {
      "revenue": revenue,
      "cost": cost,
      "gross_profit": profit,
      "margin_pct": round(margin_pct, 1),
      "markup_pct": round(markup_pct, 1),
      "formatted": (f"Revenue: {currency} {revenue:,.0f}\nCost: {currency} {cost:,.0f}\nProfit: {currency} {profit:,.0f}\nMargin: {margin_pct:.1f}%")
    }

def break_even(fixed_costs: float, price_per_unit: float, variable_cost_per_unit: float, currency: str = "KES") -> dict:
    contribution_margin = price_per_unit - variable_cost_per_unit
    if contribution_margin <= 0: return {"achievable": False}
    units = fixed_costs / contribution_margin
    revenue = units * price_per_unit
    return {
      "break_even_units": round(units, 0),
      "break_even_revenue": round(revenue, 2),
      "contribution_margin": contribution_margin,
      "formatted": f"Break-even: {units:.0f} units\n= {currency} {revenue:,.0f} revenue"
    }

def cash_runway(current_balance: float, monthly_burn: float, currency: str = "KES") -> dict:
    if monthly_burn <= 0: return {"months": None, "status": "no_burn"}
    months = current_balance / monthly_burn
    from datetime import datetime, timedelta
    zero_date = (datetime.now() + timedelta(days=months * 30)).strftime("%B %Y")
    status = "CRITICAL" if months < 1 else "WARNING" if months < 3 else "OK"
    return {
      "months": round(months, 1),
      "zero_date": zero_date,
      "daily_burn": round(monthly_burn / 30, 2),
      "status": status,
      "formatted": f" CASH RUNWAY\nCurrent balance: {currency} {current_balance:,.0f}\nMonthly burn: {currency} {monthly_burn:,.0f}\n\nRunway: {months:.1f} months\nMoney runs out: {zero_date}"
    }

def calc_corporate_tax(net_profit: float, resident: bool = True, currency: str = "KES", as_of=None) -> dict:
    """Kenya corporate income tax at the resident (30%) or non-resident permanent-establishment (37.5%) rate of the
    rule version in force (fee/jurisdictions/kenya/rules_*.json, shared with the Rust engine; queue A-30).
    Same algorithm as Rust corporate_income_tax / taxation::kenya_corporate_income_tax (a loss gives 0)."""
    try:  # imported as formulas.ke_business (fee_engine service) or top-level (formula_registry adds this folder)
        from .rule_versions import select_pack
    except ImportError:
        from rule_versions import select_pack
    pack = select_pack("kenya", as_of)
    rules = pack["rules"]
    rate = rules["corporate_tax_rate_resident"] if resident else rules["corporate_tax_rate_non_resident"]
    tax = max(0, net_profit * rate)
    return {
        "net_profit": net_profit,
        "tax_rate": rate,
        "tax_payable": round(tax, 2),
        "rule_version": pack["version"],
        "formatted": f" CORPORATE TAX\nNet Profit: {currency} {net_profit:,.0f}\nRate: {rate*100:g}%\nTax Due: {currency} {tax:,.0f}"
    }

def calc_wear_and_tear_class_1(asset_value: float, currency: str = "KES") -> dict:
    allowance = asset_value * 0.25
    return {
        "asset_value": asset_value,
        "allowance": round(allowance, 2),
        "wdv": round(asset_value - allowance, 2),
        "formatted": f" WEAR & TEAR (Class 1)\nAsset Value: {currency} {asset_value:,.0f}\nAllowance: {currency} {allowance:,.0f}\nWDV: {currency} {asset_value - allowance:,.0f}"
    }

# --- NEW RATIOS AND METRICS ---

def calc_current_ratio(current_assets: float, current_liabilities: float) -> dict:
    ratio = current_assets / current_liabilities if current_liabilities > 0 else 0
    return {"current_ratio": round(ratio, 2), "formatted": f" Current Ratio: {ratio:.2f}"}

def calc_quick_ratio(current_assets: float, inventory: float, current_liabilities: float) -> dict:
    ratio = (current_assets - inventory) / current_liabilities if current_liabilities > 0 else 0
    return {"quick_ratio": round(ratio, 2), "formatted": f" Quick Ratio (Acid Test): {ratio:.2f}"}

def calc_debt_to_equity(total_debt: float, total_equity: float) -> dict:
    ratio = total_debt / total_equity if total_equity > 0 else 0
    return {"debt_to_equity": round(ratio, 2), "formatted": f" Debt to Equity Ratio: {ratio:.2f}"}

def calc_return_on_equity(net_income: float, average_shareholders_equity: float) -> dict:
    roe = (net_income / average_shareholders_equity) if average_shareholders_equity > 0 else 0
    return {"roe_pct": round(roe * 100, 2), "formatted": f" Return on Equity (ROE): {roe*100:.2f}%"}

def calc_return_on_assets(net_income: float, average_total_assets: float) -> dict:
    roa = (net_income / average_total_assets) if average_total_assets > 0 else 0
    return {"roa_pct": round(roa * 100, 2), "formatted": f" Return on Assets (ROA): {roa*100:.2f}%"}

def calc_interest_coverage_ratio(ebit: float, interest_expense: float) -> dict:
    ratio = ebit / interest_expense if interest_expense > 0 else 0
    return {"interest_coverage_ratio": round(ratio, 2), "formatted": f" Interest Coverage: {ratio:.2f}x"}

def calc_ebitda(net_income: float, interest: float, taxes: float, depreciation: float, amortization: float) -> dict:
    ebitda = net_income + interest + taxes + depreciation + amortization
    return {"ebitda": round(ebitda, 2), "formatted": f" EBITDA: {ebitda:,.2f}"}

def calc_net_present_value(initial_investment: float, discount_rate: float, cash_flows: list[float]) -> dict:
    npv = -initial_investment
    for t, cf in enumerate(cash_flows):
        npv += cf / ((1 + discount_rate) ** (t + 1))
    return {
        "npv": round(npv, 2),
        "is_profitable": npv > 0,
        "formatted": f" NET PRESENT VALUE (NPV)\nNPV: {npv:,.2f}\nDecision: {'Accept' if npv > 0 else 'Reject'}"
    }

def calc_payback_period(initial_investment: float, annual_cash_flow: float) -> dict:
    if annual_cash_flow <= 0: return {"payback_years": None}
    years = initial_investment / annual_cash_flow
    return {"payback_years": round(years, 2), "formatted": f" Payback Period: {years:.2f} years"}
