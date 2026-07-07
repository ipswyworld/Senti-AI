"""
Quantitative Portfolio Optimization
"""
import math

def calc_portfolio_expected_return(weights: list[float], expected_returns: list[float]) -> dict:
    if len(weights) != len(expected_returns): return {"error": "Array lengths must match"}
    port_return = sum(w * r for w, r in zip(weights, expected_returns))
    return {"portfolio_expected_return": round(port_return, 4), "formatted": f" Expected Return: {port_return*100:.2f}%"}

def calc_portfolio_variance_2_asset(w1: float, w2: float, var1: float, var2: float, cov12: float) -> dict:
    port_var = (w1 ** 2) * var1 + (w2 ** 2) * var2 + 2 * w1 * w2 * cov12
    return {"portfolio_variance": round(port_var, 6), "formatted": f" Portfolio Variance: {port_var:.6f}"}

def calc_markowitz_utility(expected_return: float, risk_aversion_coefficient: float, portfolio_variance: float) -> dict:
    utility = expected_return - 0.5 * risk_aversion_coefficient * portfolio_variance
    return {"markowitz_utility": round(utility, 4), "formatted": f" Utility Score: {utility:.4f}"}

def calc_risk_parity_weight_2_asset(vol1: float, vol2: float) -> dict:
    """Naive risk parity weights for 2 uncorrelated assets (Inverse Volatility)"""
    inv_vol1 = 1 / vol1 if vol1 > 0 else 0
    inv_vol2 = 1 / vol2 if vol2 > 0 else 0
    total_inv = inv_vol1 + inv_vol2
    if total_inv == 0: return {"w1": 0, "w2": 0}
    w1 = inv_vol1 / total_inv
    w2 = inv_vol2 / total_inv
    return {"weight_asset_1": round(w1, 4), "weight_asset_2": round(w2, 4), "formatted": f" Risk Parity\nW1: {w1*100:.1f}%\nW2: {w2*100:.1f}%"}

def calc_sortino_downside_deviation(returns: list[float], target_return: float) -> dict:
    downside_squared = sum((target_return - r) ** 2 for r in returns if r < target_return)
    if len(returns) == 0: return {"downside_deviation": 0}
    downside_dev = math.sqrt(downside_squared / len(returns))
    return {"downside_deviation": round(downside_dev, 4), "formatted": f" Downside Deviation: {downside_dev:.4f}"}

def calc_ulcer_index(drawdowns: list[float]) -> dict:
    """A measure of the depth and duration of drawdowns"""
    if not drawdowns: return {"ulcer_index": 0}
    squared_drawdowns = sum(d ** 2 for d in drawdowns)
    ui = math.sqrt(squared_drawdowns / len(drawdowns))
    return {"ulcer_index": round(ui, 4), "formatted": f" Ulcer Index: {ui:.4f}"}

def calc_active_share(portfolio_weights: list[float], benchmark_weights: list[float]) -> dict:
    if len(portfolio_weights) != len(benchmark_weights): return {"error": "Array lengths must match"}
    active_share = 0.5 * sum(abs(p - b) for p, b in zip(portfolio_weights, benchmark_weights))
    return {"active_share": round(active_share, 4), "formatted": f" Active Share: {active_share*100:.2f}%"}

def calc_kelly_criterion(win_probability: float, win_loss_ratio: float) -> dict:
    """Kelly fraction = W - ((1 - W) / R)"""
    if win_loss_ratio <= 0: return {"kelly_fraction": 0}
    k = win_probability - ((1 - win_probability) / win_loss_ratio)
    k = max(0, min(1, k)) # constrain between 0 and 100%
    return {"kelly_fraction": round(k, 4), "formatted": f" Optimal Kelly Bet: {k*100:.2f}%"}
