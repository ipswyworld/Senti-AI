"""
Statistics, Quant, and Risk Math
"""
import math

def calc_mean(values: list[float]) -> dict:
    if not values: return {"mean": 0}
    avg = sum(values) / len(values)
    return {"mean": round(avg, 4), "count": len(values), "formatted": f" Mean: {avg:.4f}"}

def calc_median(values: list[float]) -> dict:
    if not values: return {"median": 0}
    s = sorted(values)
    n = len(s)
    mid = n // 2
    median = (s[mid - 1] + s[mid]) / 2 if n % 2 == 0 else s[mid]
    return {"median": round(median, 4), "formatted": f" Median: {median:.4f}"}

def calc_mode(values: list[float]) -> dict:
    if not values: return {"mode": []}
    counts = {}
    for v in values: counts[v] = counts.get(v, 0) + 1
    max_count = max(counts.values())
    modes = [k for k, v in counts.items() if v == max_count]
    return {"mode": modes, "formatted": f" Mode: {modes}"}

def calc_variance(values: list[float], sample: bool = True) -> dict:
    if len(values) < 2: return {"variance": 0}
    mu = sum(values) / len(values)
    var = sum((x - mu) ** 2 for x in values) / (len(values) - (1 if sample else 0))
    return {"variance": round(var, 4), "formatted": f" Variance: {var:.4f}"}

def calc_standard_deviation(values: list[float], sample: bool = True) -> dict:
    var_dict = calc_variance(values, sample)
    std = math.sqrt(var_dict["variance"])
    return {"std_dev": round(std, 4), "variance": var_dict["variance"], "formatted": f" Std Dev: {std:.4f}"}

def calc_standard_error_of_mean(std_dev: float, sample_size: int) -> dict:
    if sample_size <= 0: return {"standard_error": 0}
    se = std_dev / math.sqrt(sample_size)
    return {"standard_error": round(se, 4), "formatted": f" Standard Error: {se:.4f}"}

def calc_coefficient_of_variation(std_dev: float, mean: float) -> dict:
    if mean == 0: return {"cv": 0}
    cv = std_dev / mean
    return {"coefficient_of_variation": round(cv, 4), "formatted": f" CV: {cv*100:.2f}%"}

def calc_covariance(asset_a_returns: list[float], asset_b_returns: list[float], sample: bool = True) -> dict:
    if len(asset_a_returns) != len(asset_b_returns) or len(asset_a_returns) < 2:
        return {"error": "Arrays must be same length and > 1"}
    n = len(asset_a_returns)
    mean_a = sum(asset_a_returns) / n
    mean_b = sum(asset_b_returns) / n
    covar = sum((a - mean_a) * (b - mean_b) for a, b in zip(asset_a_returns, asset_b_returns)) / (n - (1 if sample else 0))
    return {"covariance": round(covar, 6), "formatted": f" Covariance: {covar:.6f}"}

def calc_correlation_coefficient(covariance: float, std_dev_a: float, std_dev_b: float) -> dict:
    if std_dev_a == 0 or std_dev_b == 0: return {"correlation": 0}
    corr = covariance / (std_dev_a * std_dev_b)
    # Floating point precision can sometimes push it slightly past 1 or -1
    corr = max(-1.0, min(1.0, corr))
    return {"correlation": round(corr, 4), "formatted": f" Correlation: {corr:.4f}"}

def calc_sharpe_ratio(expected_return: float, risk_free_rate: float, portfolio_std_dev: float) -> dict:
    if portfolio_std_dev == 0: return {"sharpe_ratio": 0}
    sharpe = (expected_return - risk_free_rate) / portfolio_std_dev
    return {
        "sharpe_ratio": round(sharpe, 4),
        "interpretation": "Excellent" if sharpe >= 2.0 else ("Good" if sharpe >= 1.0 else "Sub-optimal"),
        "formatted": f" SHARPE RATIO\nRatio: {sharpe:.4f}"
    }

def calc_sortino_ratio(expected_return: float, risk_free_rate: float, downside_deviation: float) -> dict:
    if downside_deviation == 0: return {"sortino_ratio": 0}
    sortino = (expected_return - risk_free_rate) / downside_deviation
    return {
        "sortino_ratio": round(sortino, 4),
        "formatted": f" SORTINO RATIO\nRatio: {sortino:.4f}"
    }

def calc_beta(asset_returns: list[float], market_returns: list[float]) -> dict:
    covar_dict = calc_covariance(asset_returns, market_returns)
    if "error" in covar_dict: return covar_dict
    market_var = calc_variance(market_returns)["variance"]
    if market_var == 0: return {"beta": 0}
    beta = covar_dict["covariance"] / market_var
    return {
        "beta": round(beta, 4),
        "interpretation": "More volatile than market" if beta > 1 else "Less volatile than market",
        "formatted": f" BETA\nBeta: {beta:.4f}"
    }

def calc_capm_expected_return(risk_free_rate: float, beta: float, expected_market_return: float) -> dict:
    """Capital Asset Pricing Model"""
    exp_return = risk_free_rate + beta * (expected_market_return - risk_free_rate)
    return {
        "capm_expected_return": round(exp_return, 4),
        "formatted": f" CAPM EXPECTED RETURN\nReturn: {exp_return*100:.2f}%"
    }

def calc_wacc(equity: float, debt: float, cost_of_equity: float, cost_of_debt: float, tax_rate: float) -> dict:
    """Weighted Average Cost of Capital"""
    total_value = equity + debt
    if total_value == 0: return {"wacc": 0}
    weight_equity = equity / total_value
    weight_debt = debt / total_value
    wacc = (weight_equity * cost_of_equity) + (weight_debt * cost_of_debt * (1 - tax_rate))
    return {
        "wacc": round(wacc, 4),
        "formatted": f" WACC\nCost of Capital: {wacc*100:.2f}%"
    }

def calc_z_score(value: float, mean: float, std_dev: float) -> dict:
    if std_dev == 0: return {"z_score": 0}
    z = (value - mean) / std_dev
    return {"z_score": round(z, 4), "formatted": f" Z-Score: {z:.4f}"}

def calc_value_at_risk_parametric(portfolio_value: float, expected_return: float, std_dev: float, z_score: float = 1.645) -> dict:
    """Parametric VaR (default z_score 1.645 for 95% confidence)"""
    var = portfolio_value * (z_score * std_dev - expected_return)
    return {
        "var_amount": round(var, 2),
        "formatted": f" VALUE AT RISK (VaR)\nPotential Loss Amount: {var:,.2f}"
    }

def calc_combinations(n: int, r: int) -> dict:
    """nCr = n! / (r! * (n-r)!)"""
    if r < 0 or r > n: return {"combinations": 0}
    comb = math.comb(n, r)
    return {"combinations": comb, "formatted": f" Combinations (nCr): {comb:,.0f}"}

def calc_permutations(n: int, r: int) -> dict:
    """nPr = n! / (n-r)!"""
    if r < 0 or r > n: return {"permutations": 0}
    perm = math.perm(n, r)
    return {"permutations": perm, "formatted": f" Permutations (nPr): {perm:,.0f}"}

def calc_binomial_probability(n: int, k: int, p: float) -> dict:
    """Probability of exactly k successes in n trials with probability p"""
    if k < 0 or k > n or p < 0 or p > 1: return {"probability": 0}
    prob = math.comb(n, k) * (p ** k) * ((1 - p) ** (n - k))
    return {"binomial_probability": round(prob, 6), "formatted": f" Binomial Prob: {prob*100:.4f}%"}
