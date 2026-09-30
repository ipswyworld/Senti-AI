"""
Advanced Quantitative Trading & Technical Indicators
(Genuine, parameterized formulas)
"""
import math

def calc_simple_moving_average(prices: list[float], period: int) -> dict:
    if len(prices) < period or period <= 0: return {"sma": 0, "error": "Insufficient data"}
    sma = sum(prices[-period:]) / period
    return {"sma": round(sma, 4), "period": period, "formatted": f" SMA({period}): {sma:.4f}"}

def calc_exponential_moving_average(prices: list[float], period: int) -> dict:
    if len(prices) < period or period <= 0: return {"ema": 0, "error": "Insufficient data"}
    multiplier = 2 / (period + 1)
    ema = sum(prices[:period]) / period # Simple SMA for initial value
    for price in prices[period:]:
        ema = (price - ema) * multiplier + ema
    return {"ema": round(ema, 4), "period": period, "formatted": f" EMA({period}): {ema:.4f}"}

def _ema_series(values: list[float], period: int) -> list[float]:
    """EMA at every index >= period-1, seeded with the SMA of the first `period`
    values. out[i] corresponds to values[i + period - 1]. Underscore-prefixed so
    the registry's auto-loader does not expose it as a formula."""
    k = 2 / (period + 1)
    ema = sum(values[:period]) / period
    out = [ema]
    for v in values[period:]:
        ema = (v - ema) * k + ema
        out.append(ema)
    return out

def calc_macd(prices: list[float], fast_period: int = 12, slow_period: int = 26, signal_period: int = 9) -> dict:
    """Standard MACD: fast EMA - slow EMA, signal = EMA of the MACD series,
    histogram = MACD - signal. Returns the latest values. Previously returned
    only the MACD line (the signal line was "approximated" by omission)."""
    if min(fast_period, slow_period, signal_period) <= 0 or fast_period >= slow_period:
        return {"macd": 0, "error": "Need 0 < fast_period < slow_period and signal_period > 0"}
    if len(prices) < slow_period + signal_period - 1:
        return {"macd": 0, "error": "Insufficient data"}
    fast = _ema_series(prices, fast_period)
    slow = _ema_series(prices, slow_period)
    offset = slow_period - fast_period          # align fast[] to slow[] on the same price index
    macd_series = [fast[j + offset] - slow[j] for j in range(len(slow))]
    signal_series = _ema_series(macd_series, signal_period)
    macd_line = macd_series[-1]
    signal_line = signal_series[-1]
    histogram = macd_line - signal_line
    return {
        "macd_line": round(macd_line, 4),
        "signal_line": round(signal_line, 4),
        "histogram": round(histogram, 4),
        "formatted": f" MACD: {macd_line:.4f}  Signal: {signal_line:.4f}  Hist: {histogram:.4f}",
    }

def calc_relative_strength_index(prices: list[float], period: int = 14) -> dict:
    if len(prices) <= period: return {"rsi": 0, "error": "Insufficient data"}
    gains, losses = [], []
    for i in range(1, len(prices)):
        change = prices[i] - prices[i-1]
        gains.append(change if change > 0 else 0)
        losses.append(abs(change) if change < 0 else 0)
    
    avg_gain = sum(gains[-period:]) / period
    avg_loss = sum(losses[-period:]) / period
    if avg_loss == 0: return {"rsi": 100}
    
    rs = avg_gain / avg_loss
    rsi = 100 - (100 / (1 + rs))
    return {"rsi": round(rsi, 2), "formatted": f" RSI({period}): {rsi:.2f}"}

def calc_bollinger_bands(prices: list[float], period: int = 20, num_std_dev: float = 2.0) -> dict:
    if len(prices) < period: return {"error": "Insufficient data"}
    window = prices[-period:]
    sma = sum(window) / period
    variance = sum((x - sma) ** 2 for x in window) / period
    std_dev = math.sqrt(variance)
    upper_band = sma + (num_std_dev * std_dev)
    lower_band = sma - (num_std_dev * std_dev)
    return {
        "middle_band": round(sma, 4),
        "upper_band": round(upper_band, 4),
        "lower_band": round(lower_band, 4),
        "formatted": f" Bollinger Bands\nUpper: {upper_band:.2f}\nMid: {sma:.2f}\nLower: {lower_band:.2f}"
    }

def calc_average_true_range(highs: list[float], lows: list[float], closes: list[float], period: int = 14) -> dict:
    if len(highs) <= period or len(lows) != len(highs) or len(closes) != len(highs):
        return {"error": "Invalid input arrays"}
    true_ranges = []
    for i in range(1, len(highs)):
        tr1 = highs[i] - lows[i]
        tr2 = abs(highs[i] - closes[i-1])
        tr3 = abs(lows[i] - closes[i-1])
        true_ranges.append(max(tr1, tr2, tr3))
    atr = sum(true_ranges[-period:]) / period
    return {"atr": round(atr, 4), "formatted": f" ATR({period}): {atr:.4f}"}

def calc_stochastic_oscillator(current_close: float, period_lows: list[float], period_highs: list[float]) -> dict:
    lowest_low = min(period_lows)
    highest_high = max(period_highs)
    if highest_high == lowest_low: return {"stochastic_k": 0}
    k = ((current_close - lowest_low) / (highest_high - lowest_low)) * 100
    return {"stochastic_k": round(k, 2), "formatted": f" Stochastic %K: {k:.2f}%"}

def calc_on_balance_volume(closes: list[float], volumes: list[float]) -> dict:
    if len(closes) != len(volumes) or len(closes) < 2: return {"error": "Invalid inputs"}
    obv = volumes[0]
    for i in range(1, len(closes)):
        if closes[i] > closes[i-1]: obv += volumes[i]
        elif closes[i] < closes[i-1]: obv -= volumes[i]
    return {"obv": round(obv, 2), "formatted": f" OBV: {obv:,.2f}"}

def calc_vwap(typical_prices: list[float], volumes: list[float]) -> dict:
    if len(typical_prices) != len(volumes) or not typical_prices: return {"error": "Invalid inputs"}
    cumulative_pv = sum(p * v for p, v in zip(typical_prices, volumes))
    cumulative_volume = sum(volumes)
    vwap = cumulative_pv / cumulative_volume if cumulative_volume > 0 else 0
    return {"vwap": round(vwap, 4), "formatted": f" VWAP: {vwap:.4f}"}

def calc_rate_of_change(current_price: float, price_n_periods_ago: float) -> dict:
    if price_n_periods_ago == 0: return {"roc": 0}
    roc = ((current_price - price_n_periods_ago) / price_n_periods_ago) * 100
    return {"roc_pct": round(roc, 2), "formatted": f" ROC: {roc:.2f}%"}

def calc_williams_percent_r(current_close: float, period_highs: list[float], period_lows: list[float]) -> dict:
    hh = max(period_highs)
    ll = min(period_lows)
    if hh == ll: return {"williams_r": 0}
    r = ((hh - current_close) / (hh - ll)) * -100
    return {"williams_r": round(r, 2), "formatted": f" Williams %R: {r:.2f}%"}

def calc_commodity_channel_index(typical_price: float, sma_tp: float, mean_deviation: float) -> dict:
    if mean_deviation == 0: return {"cci": 0}
    cci = (typical_price - sma_tp) / (0.015 * mean_deviation)
    return {"cci": round(cci, 2), "formatted": f" CCI: {cci:.2f}"}
