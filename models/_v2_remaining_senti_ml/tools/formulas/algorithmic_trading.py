"""
Algorithmic Trading and Market Microstructure
"""
import math

def calc_time_weighted_average_price(prices: list[float]) -> dict:
    if not prices: return {"twap": 0, "error": "Empty price list"}
    twap = sum(prices) / len(prices)
    return {"twap": round(twap, 4), "formatted": f" TWAP: {twap:.4f}"}

def calc_execution_slippage(execution_price: float, expected_price: float, quantity: float, side: str = "buy") -> dict:
    """Calculates slippage in absolute terms and basis points (bps)"""
    if expected_price <= 0: return {"slippage_bps": 0}
    if side.lower() == "buy":
        slippage_per_unit = execution_price - expected_price
    else:
        slippage_per_unit = expected_price - execution_price
        
    total_slippage_cost = slippage_per_unit * quantity
    slippage_bps = (slippage_per_unit / expected_price) * 10000
    
    return {
        "slippage_per_unit": round(slippage_per_unit, 4),
        "total_slippage_cost": round(total_slippage_cost, 2),
        "slippage_bps": round(slippage_bps, 2),
        "formatted": f" SLIPPAGE\nCost: {total_slippage_cost:,.2f}\nBps: {slippage_bps:.2f}"
    }

def calc_order_book_imbalance(best_bid_volume: float, best_ask_volume: float) -> dict:
    """OIB = (Bid Vol - Ask Vol) / (Bid Vol + Ask Vol). Range [-1, 1]"""
    total_vol = best_bid_volume + best_ask_volume
    if total_vol == 0: return {"imbalance": 0}
    oib = (best_bid_volume - best_ask_volume) / total_vol
    direction = "Bullish" if oib > 0.2 else ("Bearish" if oib < -0.2 else "Neutral")
    return {"order_book_imbalance": round(oib, 4), "direction": direction, "formatted": f" OIB: {oib:.4f} ({direction})"}

def calc_half_kelly_criterion(win_probability: float, win_loss_ratio: float) -> dict:
    """Half-Kelly is heavily preferred by quants to reduce volatility"""
    if win_loss_ratio <= 0: return {"half_kelly_fraction": 0}
    k = win_probability - ((1 - win_probability) / win_loss_ratio)
    half_k = max(0, min(0.5, k / 2)) # Cap at 50% max allocation
    return {"half_kelly_fraction": round(half_k, 4), "formatted": f" Half-Kelly Bet: {half_k*100:.2f}%"}

def calc_bid_ask_spread_bps(best_bid: float, best_ask: float) -> dict:
    if best_bid == 0 or best_ask == 0: return {"spread_bps": 0}
    mid_price = (best_bid + best_ask) / 2
    spread = best_ask - best_bid
    bps = (spread / mid_price) * 10000
    return {"spread_bps": round(bps, 2), "spread_absolute": round(spread, 4), "formatted": f" Spread: {bps:.2f} bps"}

def calc_information_coefficient(alpha: float, tracking_error: float) -> dict:
    """Measures a manager's skill in generating active returns"""
    ic = alpha / tracking_error if tracking_error > 0 else 0
    return {"information_coefficient": round(ic, 4), "formatted": f" Info Coefficient (IC): {ic:.4f}"}

def calc_batting_average(winning_trades: int, total_trades: int) -> dict:
    ba = winning_trades / total_trades if total_trades > 0 else 0
    return {"batting_average_pct": round(ba * 100, 2), "formatted": f" Batting Average: {ba*100:.2f}%"}

def calc_profit_factor(gross_profit: float, gross_loss: float) -> dict:
    pf = gross_profit / abs(gross_loss) if gross_loss != 0 else float('inf')
    return {"profit_factor": round(pf, 4) if pf != float('inf') else "Infinity", "formatted": f" Profit Factor: {pf:.2f}"}

def calc_expectancy(win_rate: float, avg_win: float, avg_loss: float) -> dict:
    loss_rate = 1 - win_rate
    exp = (win_rate * avg_win) - (loss_rate * abs(avg_loss))
    return {"expectancy": round(exp, 4), "formatted": f" Trade Expectancy: {exp:.2f} per trade"}
