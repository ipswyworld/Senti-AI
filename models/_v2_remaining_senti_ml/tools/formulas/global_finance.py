"""
Global Finance, FX, and International Trade
"""

def covered_interest_rate_parity(spot_rate: float, interest_rate_domestic: float, interest_rate_foreign: float, days: int = 360) -> dict:
    forward_rate = spot_rate * ((1 + interest_rate_domestic * (days / 360)) / (1 + interest_rate_foreign * (days / 360)))
    return {"implied_forward_rate": round(forward_rate, 4), "formatted": f" CIRP Forward Rate: {forward_rate:.4f}"}

def relative_purchasing_power_parity(spot_rate: float, inflation_domestic: float, inflation_foreign: float) -> dict:
    expected_spot = spot_rate * ((1 + inflation_domestic) / (1 + inflation_foreign))
    return {"expected_spot_rate": round(expected_spot, 4), "formatted": f" Relative PPP Expected Spot: {expected_spot:.4f}"}

def international_fisher_effect(interest_rate_domestic: float, interest_rate_foreign: float) -> dict:
    expected_exchange_rate_change = (1 + interest_rate_domestic) / (1 + interest_rate_foreign) - 1
    return {"expected_fx_change_pct": round(expected_exchange_rate_change * 100, 2), "formatted": f" IFE Expected FX Shift: {expected_exchange_rate_change*100:.2f}%"}

def forward_premium_discount(forward_rate: float, spot_rate: float, days: int = 360) -> dict:
    premium = ((forward_rate - spot_rate) / spot_rate) * (360 / days) if spot_rate > 0 else 0
    status = "Premium" if premium > 0 else "Discount"
    return {"annualized_premium_discount_pct": round(premium * 100, 2), "status": status, "formatted": f" Forward {status}: {premium*100:.2f}%"}

def country_risk_premium(sovereign_yield_spread: float, equity_market_volatility: float, sovereign_bond_volatility: float) -> dict:
    if sovereign_bond_volatility == 0: return {"crp_pct": 0, "error": "Bond volatility cannot be zero"}
    crp = sovereign_yield_spread * (equity_market_volatility / sovereign_bond_volatility)
    return {"crp_pct": round(crp * 100, 2), "formatted": f" Country Risk Premium (CRP): {crp*100:.2f}%"}

def emerging_market_cost_of_equity(risk_free_rate: float, beta: float, equity_risk_premium: float, country_risk_premium: float) -> dict:
    coe = risk_free_rate + beta * (equity_risk_premium + country_risk_premium)
    return {"emerging_market_coe_pct": round(coe * 100, 2), "formatted": f" Emerging Market CoE: {coe*100:.2f}%"}

def triangular_arbitrage_profit(rate_a_b: float, rate_b_c: float, rate_a_c: float, principal_a: float) -> dict:
    """Calculates risk-free profit from currency mispricing across 3 pairs."""
    implied_cross_rate = rate_a_b * rate_b_c
    profit = principal_a * (implied_cross_rate / rate_a_c) - principal_a if rate_a_c > 0 else 0
    arbitrage_possible = profit > 0
    return {
        "implied_rate": round(implied_cross_rate, 4),
        "arbitrage_profit": round(profit, 2),
        "arbitrage_possible": arbitrage_possible,
        "formatted": f" Triangular Arbitrage\nImplied: {implied_cross_rate:.4f} vs Actual: {rate_a_c:.4f}\nProfit: {profit:,.2f}"
    }

def landed_cost(fob_price: float, freight: float, insurance: float, import_duty_pct: float, local_taxes_pct: float, customs_clearance: float) -> dict:
    cif = fob_price + freight + insurance
    duty_amount = cif * import_duty_pct
    local_tax_amount = (cif + duty_amount) * local_taxes_pct
    total_landed = cif + duty_amount + local_tax_amount + customs_clearance
    return {
        "cif_value": round(cif, 2),
        "duty_paid": round(duty_amount, 2),
        "taxes_paid": round(local_tax_amount, 2),
        "total_landed_cost": round(total_landed, 2),
        "formatted": f" GLOBAL LOGISTICS\nCIF: {cif:,.2f}\nDuties & Taxes: {duty_amount + local_tax_amount:,.2f}\nTotal Landed Cost: {total_landed:,.2f}"
    }
