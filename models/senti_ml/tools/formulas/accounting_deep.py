"""
Advanced Accounting Ratios and Deep Corporate Metrics
"""

def asset_turnover_ratio(net_sales: float, average_total_assets: float) -> dict:
    ratio = net_sales / average_total_assets if average_total_assets > 0 else 0
    return {"asset_turnover": round(ratio, 4), "formatted": f" Asset Turnover: {ratio:.2f}x"}

def inventory_turnover_ratio(cogs: float, average_inventory: float) -> dict:
    ratio = cogs / average_inventory if average_inventory > 0 else 0
    return {"inventory_turnover": round(ratio, 4), "formatted": f" Inventory Turnover: {ratio:.2f}x"}

def days_sales_outstanding(accounts_receivable: float, total_credit_sales: float, days: int = 365) -> dict:
    dso = (accounts_receivable / total_credit_sales) * days if total_credit_sales > 0 else 0
    return {"dso_days": round(dso, 2), "formatted": f" DSO: {dso:.1f} days"}

def days_payable_outstanding(accounts_payable: float, cogs: float, days: int = 365) -> dict:
    dpo = (accounts_payable / cogs) * days if cogs > 0 else 0
    return {"dpo_days": round(dpo, 2), "formatted": f" DPO: {dpo:.1f} days"}

def days_inventory_outstanding(average_inventory: float, cogs: float, days: int = 365) -> dict:
    dio = (average_inventory / cogs) * days if cogs > 0 else 0
    return {"dio_days": round(dio, 2), "formatted": f" DIO: {dio:.1f} days"}

def cash_conversion_cycle(dio: float, dso: float, dpo: float) -> dict:
    ccc = dio + dso - dpo
    return {"ccc_days": round(ccc, 2), "formatted": f" Cash Conversion Cycle: {ccc:.1f} days"}

def return_on_capital_employed(ebit: float, capital_employed: float) -> dict:
    roce = ebit / capital_employed if capital_employed > 0 else 0
    return {"roce_pct": round(roce, 4), "formatted": f" ROCE: {roce*100:.2f}%"}

def dupont_analysis_3_step(net_profit_margin: float, asset_turnover: float, equity_multiplier: float) -> dict:
    roe = net_profit_margin * asset_turnover * equity_multiplier
    return {"roe_dupont": round(roe, 4), "formatted": f" DuPont ROE: {roe*100:.2f}%"}

def equity_multiplier(total_assets: float, total_equity: float) -> dict:
    em = total_assets / total_equity if total_equity > 0 else 0
    return {"equity_multiplier": round(em, 4), "formatted": f" Equity Multiplier: {em:.2f}x"}

def altman_z_score(working_capital: float, retained_earnings: float, ebit: float, market_value_equity: float, sales: float, total_assets: float, total_liabilities: float) -> dict:
    if total_assets == 0 or total_liabilities == 0: return {"altman_z": 0, "zone": "Unknown"}
    x1 = working_capital / total_assets
    x2 = retained_earnings / total_assets
    x3 = ebit / total_assets
    x4 = market_value_equity / total_liabilities
    x5 = sales / total_assets
    z = (1.2 * x1) + (1.4 * x2) + (3.3 * x3) + (0.6 * x4) + (0.999 * x5)
    zone = "Safe" if z > 2.99 else ("Grey" if z > 1.81 else "Distress")
    return {"altman_z_score": round(z, 4), "zone": zone, "formatted": f" Altman Z-Score: {z:.2f} ({zone})"}

def operating_margin(operating_income: float, revenue: float) -> dict:
    margin = operating_income / revenue if revenue > 0 else 0
    return {"operating_margin": round(margin, 4), "formatted": f" Operating Margin: {margin*100:.2f}%"}

def free_cash_flow(operating_cash_flow: float, capital_expenditures: float) -> dict:
    fcf = operating_cash_flow - capital_expenditures
    return {"fcf": round(fcf, 2), "formatted": f" Free Cash Flow: {fcf:,.2f}"}
