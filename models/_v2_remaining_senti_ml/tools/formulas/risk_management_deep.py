"""
Deep Quantitative Risk Management
"""
import math

def calc_value_at_risk_historical(returns: list[float], portfolio_value: float, confidence_level: float = 0.95) -> dict:
    if not returns: return {"error": "Returns array empty"}
    sorted_returns = sorted(returns)
    index = int((1 - confidence_level) * len(sorted_returns))
    var_return = sorted_returns[index]
    var_amount = abs(var_return * portfolio_value) if var_return < 0 else 0
    return {"historical_var": round(var_amount, 2), "var_return_pct": round(var_return * 100, 2), "formatted": f" Historical VaR ({confidence_level*100}%): {var_amount:,.2f}"}

def calc_expected_shortfall(returns: list[float], portfolio_value: float, confidence_level: float = 0.95) -> dict:
    """Also known as Conditional VaR (CVaR)"""
    if not returns: return {"error": "Returns array empty"}
    sorted_returns = sorted(returns)
    index = int((1 - confidence_level) * len(sorted_returns))
    tail_returns = sorted_returns[:index]
    if not tail_returns: return {"expected_shortfall": 0}
    cvar_return = sum(tail_returns) / len(tail_returns)
    cvar_amount = abs(cvar_return * portfolio_value)
    return {"expected_shortfall": round(cvar_amount, 2), "cvar_return_pct": round(cvar_return * 100, 2), "formatted": f" Expected Shortfall ({confidence_level*100}%): {cvar_amount:,.2f}"}

def calc_expected_loss(probability_of_default: float, exposure_at_default: float, loss_given_default: float) -> dict:
    el = probability_of_default * exposure_at_default * loss_given_default
    return {"expected_loss": round(el, 2), "formatted": f" Expected Loss (EL): {el:,.2f}"}

def calc_unexpected_loss_simplified(exposure_at_default: float, loss_given_default: float, pd_std_dev: float) -> dict:
    ul = exposure_at_default * loss_given_default * pd_std_dev
    return {"unexpected_loss": round(ul, 2), "formatted": f" Unexpected Loss (UL): {ul:,.2f}"}

def calc_risk_adjusted_return_on_capital(revenue: float, expenses: float, expected_loss: float, economic_capital: float) -> dict:
    if economic_capital <= 0: return {"raroc": 0}
    raroc = (revenue - expenses - expected_loss) / economic_capital
    return {"raroc_pct": round(raroc * 100, 4), "formatted": f" RAROC: {raroc*100:.2f}%"}

def calc_credit_valuation_adjustment_approx(exposure: float, pd: float, lgd: float) -> dict:
    """Simplified CVA calculation"""
    cva = exposure * pd * lgd
    return {"cva": round(cva, 2), "formatted": f" Credit Valuation Adj (CVA): {cva:,.2f}"}

def calc_merton_distance_to_default(asset_value: float, debt_value: float, asset_volatility: float, risk_free_rate: float, time_to_maturity: float) -> dict:
    if asset_volatility == 0 or time_to_maturity == 0: return {"dd": 0}
    num = math.log(asset_value / debt_value) + (risk_free_rate + (asset_volatility**2) / 2) * time_to_maturity
    den = asset_volatility * math.sqrt(time_to_maturity)
    dd = num / den
    return {"distance_to_default": round(dd, 4), "formatted": f" Merton Distance to Default: {dd:.4f}"}

def calc_altman_z_score_private_non_mfg(working_capital: float, retained_earnings: float, ebit: float, book_value_equity: float, total_assets: float, total_liabilities: float) -> dict:
    """Altman Z'' Score for emerging markets and non-manufacturing privates"""
    if total_assets == 0 or total_liabilities == 0: return {"error": "Assets and Liabilities > 0 required"}
    t1 = working_capital / total_assets
    t2 = retained_earnings / total_assets
    t3 = ebit / total_assets
    t4 = book_value_equity / total_liabilities
    z = 6.56 * t1 + 3.26 * t2 + 6.72 * t3 + 1.05 * t4
    zone = "Safe" if z > 2.6 else ("Grey" if z > 1.1 else "Distress")
    return {"altman_z_double_prime": round(z, 4), "zone": zone, "formatted": f" Altman Z''-Score: {z:.2f} ({zone})"}
