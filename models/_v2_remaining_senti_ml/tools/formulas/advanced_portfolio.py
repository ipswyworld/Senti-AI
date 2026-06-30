"""
Advanced Portfolio and Hedge Fund Metrics
"""
import math

def treynor_ratio(portfolio_return: float, risk_free_rate: float, portfolio_beta: float) -> dict:
    treynor = (portfolio_return - risk_free_rate) / portfolio_beta if portfolio_beta != 0 else 0
    return {"treynor_ratio": round(treynor, 4), "formatted": f" Treynor Ratio: {treynor:.4f}"}

def jensens_alpha(portfolio_return: float, risk_free_rate: float, portfolio_beta: float, market_return: float) -> dict:
    expected_return = risk_free_rate + portfolio_beta * (market_return - risk_free_rate)
    alpha = portfolio_return - expected_return
    return {"jensens_alpha_pct": round(alpha * 100, 2), "formatted": f" Jensen's Alpha: {alpha*100:+.2f}%"}

def tracking_error(portfolio_returns: list[float], benchmark_returns: list[float]) -> dict:
    if len(portfolio_returns) != len(benchmark_returns) or len(portfolio_returns) < 2:
        return {"error": "Return arrays must match in length and be > 1"}
    diffs = [p - b for p, b in zip(portfolio_returns, benchmark_returns)]
    mean_diff = sum(diffs) / len(diffs)
    variance = sum((d - mean_diff) ** 2 for d in diffs) / (len(diffs) - 1)
    te = math.sqrt(variance)
    return {"tracking_error_pct": round(te * 100, 4), "formatted": f" Tracking Error: {te*100:.4f}%"}

def information_ratio(portfolio_return: float, benchmark_return: float, tracking_error_val: float) -> dict:
    ir = (portfolio_return - benchmark_return) / tracking_error_val if tracking_error_val > 0 else 0
    return {"information_ratio": round(ir, 4), "formatted": f" Information Ratio: {ir:.4f}"}

def maximum_drawdown(peak_value: float, trough_value: float) -> dict:
    if peak_value <= 0: return {"max_drawdown_pct": 0}
    mdd = (peak_value - trough_value) / peak_value
    return {"max_drawdown_pct": round(mdd * 100, 2), "formatted": f" Maximum Drawdown: {mdd*100:.2f}%"}

def calmar_ratio(annualized_return: float, max_drawdown_pct: float) -> dict:
    # Uses absolute value of drawdown for the ratio
    calmar = annualized_return / abs(max_drawdown_pct) if max_drawdown_pct != 0 else 0
    return {"calmar_ratio": round(calmar, 4), "formatted": f" Calmar Ratio: {calmar:.4f}"}

def omega_ratio(returns: list[float], minimum_acceptable_return: float) -> dict:
    wins = sum([r - minimum_acceptable_return for r in returns if r > minimum_acceptable_return])
    losses = sum([minimum_acceptable_return - r for r in returns if r < minimum_acceptable_return])
    omega = wins / losses if losses > 0 else float('inf')
    return {"omega_ratio": round(omega, 4) if omega != float('inf') else "Infinity", "formatted": f" Omega Ratio: {omega if isinstance(omega, str) else f'{omega:.4f}'}"}
