"""
Deep Fixed Income and Yield Curve Analytics
"""
import math

def calc_z_spread_approx(bond_price: float, cash_flows: list[float], spot_rates: list[float]) -> dict:
    """Approximates the Zero-Volatility Spread (Z-Spread) iteratively."""
    if len(cash_flows) != len(spot_rates): return {"error": "Cash flows and spot rates must match"}
    z_spread = 0.01 # start guess 100bps
    step = 0.001
    for _ in range(100):
        pv = sum([cf / ((1 + spot_rates[t] + z_spread) ** (t + 1)) for t, cf in enumerate(cash_flows)])
        if abs(pv - bond_price) < 0.01: break
        if pv > bond_price: z_spread += step
        else: z_spread -= step
    return {"z_spread_bps": round(z_spread * 10000, 2), "formatted": f" Z-Spread: {z_spread*10000:.2f} bps"}

def calc_option_adjusted_spread(z_spread_bps: float, option_cost_bps: float) -> dict:
    """OAS = Z-Spread - Option Cost (for callable bonds)"""
    oas = z_spread_bps - option_cost_bps
    return {"oas_bps": round(oas, 2), "formatted": f" OAS: {oas:.2f} bps"}

def calc_forward_rate(spot_rate_t1: float, spot_rate_t2: float, t1: float, t2: float) -> dict:
    """Calculates implied forward rate between t1 and t2"""
    if t2 <= t1: return {"error": "t2 must be > t1"}
    fwd = (((1 + spot_rate_t2) ** t2) / ((1 + spot_rate_t1) ** t1)) ** (1 / (t2 - t1)) - 1
    return {"implied_forward_rate": round(fwd, 6), "formatted": f" Forward Rate: {fwd*100:.4f}%"}

def calc_pv_basis_point(modified_duration: float, bond_price: float) -> dict:
    """Price Value of a Basis Point (PVBP)"""
    pvbp = modified_duration * bond_price * 0.0001
    return {"pvbp": round(pvbp, 4), "formatted": f" PVBP: {pvbp:.4f}"}

def calc_effective_duration(price_down: float, price_up: float, initial_price: float, yield_change: float) -> dict:
    """Effective duration for bonds with embedded options"""
    if initial_price == 0 or yield_change == 0: return {"effective_duration": 0}
    eff_dur = (price_down - price_up) / (2 * initial_price * yield_change)
    return {"effective_duration": round(eff_dur, 4), "formatted": f" Effective Duration: {eff_dur:.4f}"}

def calc_effective_convexity(price_down: float, price_up: float, initial_price: float, yield_change: float) -> dict:
    if initial_price == 0 or yield_change == 0: return {"effective_convexity": 0}
    eff_conv = (price_down + price_up - 2 * initial_price) / (initial_price * (yield_change ** 2))
    return {"effective_convexity": round(eff_conv, 4), "formatted": f" Effective Convexity: {eff_conv:.4f}"}

def calc_spread_duration(mac_duration: float) -> dict:
    """For non-treasury bonds, spread duration is approximately equal to Macaulay duration"""
    return {"spread_duration": round(mac_duration, 4), "formatted": f" Spread Duration: {mac_duration:.4f}"}

def calc_yield_to_worst(ytc: float, ytm: float, ytp: float = None) -> dict:
    yields = [ytc, ytm]
    if ytp is not None: yields.append(ytp)
    ytw = min(yields)
    return {"yield_to_worst": round(ytw, 4), "formatted": f" Yield to Worst (YTW): {ytw*100:.2f}%"}
