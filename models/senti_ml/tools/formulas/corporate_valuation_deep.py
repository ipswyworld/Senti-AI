"""
Deep Corporate Valuation and Structuring
"""
import math

def irr_from_cash_flows(cash_flows: list[float]) -> dict:
    """Internal rate of return per period: the r where sum(CF_t / (1+r)^t) = 0,
    with cash_flows[0] at t=0. Bracketed bisection (cannot diverge or return an
    unconverged number the way an unguarded Newton loop can). Raises ValueError
    when no root exists. With more than one sign change the IRR may not be unique;
    a warning is returned and the root found is one of them."""
    if len(cash_flows) < 2:
        raise ValueError("Need at least two cash flows")
    if not (any(cf < 0 for cf in cash_flows) and any(cf > 0 for cf in cash_flows)):
        raise ValueError("IRR needs at least one negative and one positive cash flow")

    def npv(rate: float) -> float:
        return sum(cf / (1.0 + rate) ** t for t, cf in enumerate(cash_flows))

    signs = [cf > 0 for cf in cash_flows if cf != 0]
    sign_changes = sum(1 for a, b in zip(signs, signs[1:]) if a != b)

    lo, hi = -0.999, 1.0
    f_lo = npv(lo)
    while npv(hi) * f_lo > 0 and hi < 1e6:    # widen the upper bracket until the sign flips
        hi *= 2
    f_hi = npv(hi)
    if f_lo * f_hi > 0:
        raise ValueError("No IRR found: NPV does not change sign over (-99.9%, +1,000,000%)")
    iterations = 0
    for _ in range(300):
        iterations += 1
        mid = (lo + hi) / 2
        f_mid = npv(mid)
        if f_lo * f_mid <= 0:
            hi = mid
        else:
            lo, f_lo = mid, f_mid
        if hi - lo < 1e-12:
            break
    rate = (lo + hi) / 2
    out = {"irr": round(rate, 8), "irr_pct": round(rate * 100, 6), "iterations": iterations,
           "formatted": f" IRR: {rate * 100:.4f}% per period"}
    if sign_changes > 1:
        out["warning"] = f"{sign_changes} sign changes in cash flows: IRR may not be unique"
    return out

def calc_mirr(cash_flows: list[float], finance_rate: float, reinvestment_rate: float) -> dict:
    """Modified Internal Rate of Return (MIRR)"""
    positive_cfs = [cf for cf in cash_flows if cf > 0]
    negative_cfs = [cf for cf in cash_flows if cf < 0]
    if not positive_cfs or not negative_cfs: return {"error": "Requires both positive and negative cash flows"}
    
    n = len(cash_flows) - 1
    pv_costs = sum(cf / ((1 + finance_rate) ** t) for t, cf in enumerate(cash_flows) if cf < 0)
    fv_inflows = sum(cf * ((1 + reinvestment_rate) ** (n - t)) for t, cf in enumerate(cash_flows) if cf > 0)
    
    if pv_costs == 0: return {"mirr": 0}
    mirr = (fv_inflows / abs(pv_costs)) ** (1 / n) - 1
    return {"mirr_pct": round(mirr * 100, 2), "formatted": f" MIRR: {mirr*100:.2f}%"}

def calc_profitability_index(pv_of_future_cash_flows: float, initial_investment: float) -> dict:
    if initial_investment <= 0: return {"pi": 0}
    pi = pv_of_future_cash_flows / initial_investment
    return {"profitability_index": round(pi, 4), "formatted": f" Profitability Index: {pi:.2f}x"}

def calc_equivalent_annual_annuity(npv: float, discount_rate: float, periods: int) -> dict:
    if discount_rate == 0: return {"eaa": npv / periods}
    eaa = (npv * discount_rate) / (1 - (1 + discount_rate) ** -periods)
    return {"eaa": round(eaa, 2), "formatted": f" Equivalent Annual Annuity: {eaa:,.2f}"}

def calc_adjusted_present_value(base_case_npv: float, pv_of_financing_effects: float) -> dict:
    apv = base_case_npv + pv_of_financing_effects
    return {"apv": round(apv, 2), "formatted": f" Adjusted Present Value (APV): {apv:,.2f}"}

def calc_h_model_valuation(current_dividend: float, high_growth_rate: float, stable_growth_rate: float, high_growth_half_life: float, cost_of_equity: float) -> dict:
    """H-Model for multi-stage dividend discount valuation"""
    if cost_of_equity <= stable_growth_rate: return {"error": "Cost of equity must be > stable growth rate"}
    term1 = (current_dividend * (1 + stable_growth_rate)) / (cost_of_equity - stable_growth_rate)
    term2 = (current_dividend * high_growth_half_life * (high_growth_rate - stable_growth_rate)) / (cost_of_equity - stable_growth_rate)
    value = term1 + term2
    return {"intrinsic_value": round(value, 2), "formatted": f" H-Model Intrinsic Value: {value:,.2f}"}

def calc_lbo_moic(exit_equity_value: float, initial_sponsor_equity: float) -> dict:
    """Multiple on Invested Capital (MOIC) for LBOs"""
    if initial_sponsor_equity <= 0: return {"moic": 0}
    moic = exit_equity_value / initial_sponsor_equity
    return {"moic": round(moic, 2), "formatted": f" LBO MOIC: {moic:.2f}x"}

def calc_lbo_irr(moic: float, hold_period_years: float) -> dict:
    if hold_period_years <= 0 or moic <= 0: return {"irr": 0}
    irr = (moic ** (1 / hold_period_years)) - 1
    return {"lbo_irr_pct": round(irr * 100, 2), "formatted": f" LBO IRR: {irr*100:.2f}%"}

def calc_wacc_cost_of_equity_capm(risk_free_rate: float, beta: float, market_risk_premium: float) -> dict:
    coe = risk_free_rate + (beta * market_risk_premium)
    return {"cost_of_equity": round(coe, 4), "formatted": f" Cost of Equity (CAPM): {coe*100:.2f}%"}

def calc_wacc_cost_of_debt_after_tax(interest_rate: float, tax_rate: float) -> dict:
    cod = interest_rate * (1 - tax_rate)
    return {"after_tax_cost_of_debt": round(cod, 4), "formatted": f" After-Tax Cost of Debt: {cod*100:.2f}%"}

def calc_degree_of_operating_leverage(percentage_change_in_ebit: float, percentage_change_in_sales: float) -> dict:
    if percentage_change_in_sales == 0: return {"dol": 0}
    dol = percentage_change_in_ebit / percentage_change_in_sales
    return {"dol": round(dol, 4), "formatted": f" Degree of Operating Leverage (DOL): {dol:.2f}x"}

def calc_degree_of_financial_leverage(percentage_change_in_eps: float, percentage_change_in_ebit: float) -> dict:
    if percentage_change_in_ebit == 0: return {"dfl": 0}
    dfl = percentage_change_in_eps / percentage_change_in_ebit
    return {"dfl": round(dfl, 4), "formatted": f" Degree of Financial Leverage (DFL): {dfl:.2f}x"}

def calc_degree_of_combined_leverage(dol: float, dfl: float) -> dict:
    dcl = dol * dfl
    return {"dcl": round(dcl, 4), "formatted": f" Degree of Combined Leverage (DCL): {dcl:.2f}x"}

def calc_economic_value_added(nopat: float, total_invested_capital: float, wacc: float) -> dict:
    eva = nopat - (total_invested_capital * wacc)
    return {"eva": round(eva, 2), "formatted": f" Economic Value Added (EVA): {eva:,.2f}"}

def calc_market_value_added(market_value_of_firm: float, total_invested_capital: float) -> dict:
    mva = market_value_of_firm - total_invested_capital
    return {"mva": round(mva, 2), "formatted": f" Market Value Added (MVA): {mva:,.2f}"}
