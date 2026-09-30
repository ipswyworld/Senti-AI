"""
Derivatives and Options Pricing (Black-Scholes & Greeks)
"""
import math


class norm:
    """The two scipy.stats.norm functions this module uses, from the standard library.

    scipy was the ONLY third-party import in the whole calculator package, and the fee_engine image is
    deliberately minimal (requirements-fee.txt has no scipy), so the container crash-looped with
    "No module named 'formulas'" (the fallback import hid the real ModuleNotFoundError: scipy). The
    standard normal CDF is exactly 0.5 * (1 + erf(x / sqrt(2))); verified equal to scipy's over a
    2,916-value grid before this replaced it.
    """

    @staticmethod
    def cdf(x: float) -> float:
        return 0.5 * (1.0 + math.erf(x / math.sqrt(2.0)))

    @staticmethod
    def pdf(x: float) -> float:
        return math.exp(-0.5 * x * x) / math.sqrt(2.0 * math.pi)

def _d1_d2(S: float, K: float, T: float, r: float, sigma: float):
    if T <= 0 or sigma <= 0: return 0, 0
    d1 = (math.log(S / K) + (r + (sigma ** 2) / 2) * T) / (sigma * math.sqrt(T))
    d2 = d1 - sigma * math.sqrt(T)
    return d1, d2

def black_scholes_call(S: float, K: float, T: float, r: float, sigma: float) -> dict:
    """S: Spot, K: Strike, T: Time to mat (years), r: Risk-free rate, sigma: Volatility"""
    if T <= 0: return {"call_price": max(0, S - K)}
    d1, d2 = _d1_d2(S, K, T, r, sigma)
    price = S * norm.cdf(d1) - K * math.exp(-r * T) * norm.cdf(d2)
    return {"call_price": round(price, 4), "formatted": f" BS Call Price: {price:.4f}"}

def black_scholes_put(S: float, K: float, T: float, r: float, sigma: float) -> dict:
    if T <= 0: return {"put_price": max(0, K - S)}
    d1, d2 = _d1_d2(S, K, T, r, sigma)
    price = K * math.exp(-r * T) * norm.cdf(-d2) - S * norm.cdf(-d1)
    return {"put_price": round(price, 4), "formatted": f" BS Put Price: {price:.4f}"}

def _bs_price_exact(S: float, K: float, T: float, r: float, sigma: float, is_call: bool) -> float:
    """Unrounded Black-Scholes price (T > 0, sigma > 0). The public pricers round to
    4 dp, which is too coarse to root-find against."""
    d1 = (math.log(S / K) + (r + sigma ** 2 / 2) * T) / (sigma * math.sqrt(T))
    d2 = d1 - sigma * math.sqrt(T)
    if is_call:
        return S * norm.cdf(d1) - K * math.exp(-r * T) * norm.cdf(d2)
    return K * math.exp(-r * T) * norm.cdf(-d2) - S * norm.cdf(-d1)

def implied_volatility_bs(premium: float, S: float, K: float, T: float, r: float, option_type: str = "call") -> dict:
    """Black-Scholes implied volatility: the sigma at which the model price equals
    the observed market premium. No closed form; solved by bisection, which is
    slower than Newton-Raphson but cannot diverge when vega is tiny (deep ITM/OTM).
    Raises ValueError on inputs with no valid solution instead of returning a number."""
    kind = option_type.lower()
    if kind not in ("call", "put"):
        raise ValueError("option_type must be 'call' or 'put'")
    if S <= 0 or K <= 0 or T <= 0:
        raise ValueError("S, K and T must be positive")
    is_call = kind == "call"
    disc = math.exp(-r * T)
    lower = max(0.0, S - K * disc) if is_call else max(0.0, K * disc - S)   # no-arbitrage floor
    upper = S if is_call else K * disc                                       # no-arbitrage ceiling
    if not (lower < premium < upper):
        raise ValueError(
            f"premium {premium} is outside the no-arbitrage range ({lower:.4f}, {upper:.4f}); no implied volatility exists"
        )
    lo, hi = 1e-6, 5.0                        # 0.0001% .. 500% annualised
    if _bs_price_exact(S, K, T, r, hi, is_call) < premium:
        raise ValueError("implied volatility exceeds 500%; input looks wrong")
    iterations = 0
    for _ in range(200):
        iterations += 1
        mid = (lo + hi) / 2
        if _bs_price_exact(S, K, T, r, mid, is_call) < premium:
            lo = mid
        else:
            hi = mid
        if hi - lo < 1e-12:
            break
    iv = (lo + hi) / 2
    return {"iv": round(iv, 6), "iv_pct": round(iv * 100, 4), "iterations": iterations,
            "formatted": f" Implied volatility: {iv * 100:.2f}%"}

def option_delta_call(S: float, K: float, T: float, r: float, sigma: float) -> dict:
    if T <= 0: return {"delta_call": 1.0 if S > K else 0.0}
    d1, _ = _d1_d2(S, K, T, r, sigma)
    delta = norm.cdf(d1)
    return {"delta_call": round(delta, 4), "formatted": f" Call Delta: {delta:.4f}"}

def option_delta_put(S: float, K: float, T: float, r: float, sigma: float) -> dict:
    if T <= 0: return {"delta_put": -1.0 if S < K else 0.0}
    d1, _ = _d1_d2(S, K, T, r, sigma)
    delta = norm.cdf(d1) - 1
    return {"delta_put": round(delta, 4), "formatted": f" Put Delta: {delta:.4f}"}

def option_gamma(S: float, K: float, T: float, r: float, sigma: float) -> dict:
    if T <= 0 or S <= 0: return {"gamma": 0}
    d1, _ = _d1_d2(S, K, T, r, sigma)
    gamma = norm.pdf(d1) / (S * sigma * math.sqrt(T))
    return {"gamma": round(gamma, 4), "formatted": f" Gamma: {gamma:.4f}"}

def option_vega(S: float, K: float, T: float, r: float, sigma: float) -> dict:
    if T <= 0: return {"vega": 0}
    d1, _ = _d1_d2(S, K, T, r, sigma)
    vega = S * norm.pdf(d1) * math.sqrt(T) * 0.01 # 1% change
    return {"vega": round(vega, 4), "formatted": f" Vega: {vega:.4f}"}

def option_theta_call(S: float, K: float, T: float, r: float, sigma: float) -> dict:
    if T <= 0: return {"theta_call": 0}
    d1, d2 = _d1_d2(S, K, T, r, sigma)
    term1 = -(S * norm.pdf(d1) * sigma) / (2 * math.sqrt(T))
    term2 = r * K * math.exp(-r * T) * norm.cdf(d2)
    theta = (term1 - term2) / 365
    return {"theta_call": round(theta, 4), "formatted": f" Call Theta (Daily): {theta:.4f}"}

def option_theta_put(S: float, K: float, T: float, r: float, sigma: float) -> dict:
    if T <= 0: return {"theta_put": 0}
    d1, d2 = _d1_d2(S, K, T, r, sigma)
    term1 = -(S * norm.pdf(d1) * sigma) / (2 * math.sqrt(T))
    term2 = r * K * math.exp(-r * T) * norm.cdf(-d2)
    theta = (term1 + term2) / 365
    return {"theta_put": round(theta, 4), "formatted": f" Put Theta (Daily): {theta:.4f}"}

def option_rho_call(S: float, K: float, T: float, r: float, sigma: float) -> dict:
    """Call rho per 1% (0.01) change in the risk-free rate, the same per-1% convention
    option_vega uses. Was missing: the registry's option_rho was a fake echo stub."""
    if T <= 0: return {"rho_call": 0}
    _, d2 = _d1_d2(S, K, T, r, sigma)
    rho = K * T * math.exp(-r * T) * norm.cdf(d2) * 0.01
    return {"rho_call": round(rho, 4), "formatted": f" Call Rho (per 1%): {rho:.4f}"}

def option_rho_put(S: float, K: float, T: float, r: float, sigma: float) -> dict:
    if T <= 0: return {"rho_put": 0}
    _, d2 = _d1_d2(S, K, T, r, sigma)
    rho = -K * T * math.exp(-r * T) * norm.cdf(-d2) * 0.01
    return {"rho_put": round(rho, 4), "formatted": f" Put Rho (per 1%): {rho:.4f}"}

def put_call_parity_put_price(call_price: float, S: float, K: float, r: float, T: float) -> dict:
    put_price = call_price + K * math.exp(-r * T) - S
    return {"implied_put_price": round(put_price, 4), "formatted": f" Implied Put Price: {put_price:.4f}"}

def put_call_parity_call_price(put_price: float, S: float, K: float, r: float, T: float) -> dict:
    call_price = put_price + S - K * math.exp(-r * T)
    return {"implied_call_price": round(call_price, 4), "formatted": f" Implied Call Price: {call_price:.4f}"}
