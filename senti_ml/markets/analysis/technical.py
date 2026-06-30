# senti_ml/markets/analysis/technical.py
# Comprehensive technical analysis engine
# All indicators computed from raw OHLCV — no TA-Lib dependency

import numpy as np
import pandas as pd
from dataclasses import dataclass, field
from typing import Optional
import logging

logger = logging.getLogger("markets.technical")


@dataclass
class IndicatorResult:
    name:    str
    value:   Optional[float]
    signal:  str    = "neutral"  # bullish|bearish|neutral|overbought|oversold
    strength:float  = 50.0       # 0-100
    description: str = ""


@dataclass
class TechnicalSuite:
    """Complete technical analysis output for one symbol/timeframe."""
    symbol:    str
    timeframe: str
    price:     float
    # Trend indicators
    sma_20:    Optional[float] = None
    sma_50:    Optional[float] = None
    sma_200:   Optional[float] = None
    ema_9:     Optional[float] = None
    ema_21:    Optional[float] = None
    ema_50:    Optional[float] = None
    ema_200:   Optional[float] = None
    # Momentum
    rsi_14:    Optional[float] = None
    rsi_signal:str             = "neutral"
    macd:      Optional[float] = None
    macd_signal:Optional[float]= None
    macd_hist: Optional[float] = None
    macd_cross:str             = "neutral"
    stoch_k:   Optional[float] = None
    stoch_d:   Optional[float] = None
    # Volatility
    bb_upper:  Optional[float] = None
    bb_mid:    Optional[float] = None
    bb_lower:  Optional[float] = None
    bb_width:  Optional[float] = None
    bb_pct:    Optional[float] = None
    atr_14:    Optional[float] = None
    atr_pct:   Optional[float] = None
    # Trend strength
    adx_14:    Optional[float] = None
    adx_signal:str             = "neutral"
    plus_di:   Optional[float] = None
    minus_di:  Optional[float] = None
    # Volume
    vwap:      Optional[float] = None
    obv:       Optional[float] = None
    volume_sma:Optional[float] = None
    volume_ratio:Optional[float]=None
    # Levels
    support_1: Optional[float] = None
    support_2: Optional[float] = None
    resist_1:  Optional[float] = None
    resist_2:  Optional[float] = None
    pivot:     Optional[float] = None
    # Patterns detected
    patterns:  list            = field(default_factory=list)
    # Composite signals
    trend:     str             = "neutral"
    momentum:  str             = "neutral"
    overall_signal: str        = "neutral"
    signal_strength:float      = 50.0
    bias:      str             = "neutral"   # bullish|slightly_bullish|neutral|slightly_bearish|bearish


def safe_float(val) -> Optional[float]:
    try:
        v = float(val)
        return v if not (np.isnan(v) or np.isinf(v)) else None
    except Exception:
        return None


class TechnicalAnalysisEngine:
    """
    Comprehensive technical analysis engine.
    All indicators computed from pandas DataFrames of OHLCV data.
    Returns a full TechnicalSuite with composite signals.
    """

    def analyze(self, df: pd.DataFrame, symbol: str, timeframe: str) -> TechnicalSuite:
        if df is None or len(df) < 20:
            return TechnicalSuite(symbol=symbol, timeframe=timeframe, price=0.0)

        close  = df["close"].astype(float)
        high   = df["high"].astype(float)
        low    = df["low"].astype(float)
        volume = df["volume"].astype(float) if "volume" in df.columns else pd.Series([0]*len(df))
        price  = safe_float(close.iloc[-1]) or 0.0

        suite = TechnicalSuite(symbol=symbol, timeframe=timeframe, price=price)

        # ── MOVING AVERAGES ────────────────────────────────────────
        if len(close) >= 20:  suite.sma_20  = safe_float(close.rolling(20).mean().iloc[-1])
        if len(close) >= 50:  suite.sma_50  = safe_float(close.rolling(50).mean().iloc[-1])
        if len(close) >= 200: suite.sma_200 = safe_float(close.rolling(200).mean().iloc[-1])

        suite.ema_9   = safe_float(close.ewm(span=9,   adjust=False).mean().iloc[-1])
        suite.ema_21  = safe_float(close.ewm(span=21,  adjust=False).mean().iloc[-1])
        suite.ema_50  = safe_float(close.ewm(span=50,  adjust=False).mean().iloc[-1])
        if len(close) >= 200:
            suite.ema_200 = safe_float(close.ewm(span=200, adjust=False).mean().iloc[-1])

        # ── RSI ───────────────────────────────────────────────────
        suite.rsi_14    = self._rsi(close, 14)
        suite.rsi_signal = (
            "overbought"  if suite.rsi_14 and suite.rsi_14 > 70 else
            "oversold"    if suite.rsi_14 and suite.rsi_14 < 30 else
            "bullish"     if suite.rsi_14 and suite.rsi_14 > 55 else
            "bearish"     if suite.rsi_14 and suite.rsi_14 < 45 else "neutral"
        )

        # ── MACD ──────────────────────────────────────────────────
        ema12 = close.ewm(span=12, adjust=False).mean()
        ema26 = close.ewm(span=26, adjust=False).mean()
        macd_line    = ema12 - ema26
        signal_line  = macd_line.ewm(span=9, adjust=False).mean()
        macd_hist    = macd_line - signal_line

        suite.macd        = safe_float(macd_line.iloc[-1])
        suite.macd_signal = safe_float(signal_line.iloc[-1])
        suite.macd_hist   = safe_float(macd_hist.iloc[-1])

        if len(macd_hist) >= 2:
            prev_state = safe_float(macd_hist.iloc[-2])
            curr_state = suite.macd_hist
            if curr_state is not None and prev_state is not None:
                suite.macd_cross = (
                    "bullish_cross" if prev_state < 0 and curr_state > 0 else
                    "bearish_cross" if prev_state > 0 and curr_state < 0 else
                    "bullish"       if curr_state > 0 else
                    "bearish"       if curr_state < 0 else "neutral"
                )

        # ── BOLLINGER BANDS ───────────────────────────────────────
        if len(close) >= 20:
            sma20    = close.rolling(20).mean()
            std20    = close.rolling(20).std()
            suite.bb_upper = safe_float((sma20 + 2*std20).iloc[-1])
            suite.bb_mid   = safe_float(sma20.iloc[-1])
            suite.bb_lower = safe_float((sma20 - 2*std20).iloc[-1])

            if suite.bb_upper and suite.bb_lower:
                bb_range       = suite.bb_upper - suite.bb_lower
                suite.bb_width = safe_float(bb_range / suite.bb_mid * 100) if suite.bb_mid else None
                suite.bb_pct   = safe_float((price - suite.bb_lower) / bb_range * 100) if bb_range > 0 else None

        # ── ATR ───────────────────────────────────────────────────
        suite.atr_14 = self._atr(high, low, close, 14)
        if suite.atr_14 and price > 0:
            suite.atr_pct = safe_float(suite.atr_14 / price * 100)

        # ── ADX ───────────────────────────────────────────────────
        adx_result = self._adx(high, low, close, 14)
        suite.adx_14   = adx_result.get("adx")
        suite.plus_di  = adx_result.get("plus_di")
        suite.minus_di = adx_result.get("minus_di")
        suite.adx_signal = (
            "strong_trend"  if suite.adx_14 and suite.adx_14 > 40 else
            "trending"      if suite.adx_14 and suite.adx_14 > 25 else
            "weak_trend"    if suite.adx_14 and suite.adx_14 > 15 else "ranging"
        )

        # ── STOCHASTIC ────────────────────────────────────────────
        stoch = self._stochastic(high, low, close, 14, 3)
        suite.stoch_k = stoch.get("k")
        suite.stoch_d = stoch.get("d")

        # ── VWAP ──────────────────────────────────────────────────
        if volume.sum() > 0:
            typical  = (high + low + close) / 3
            vwap_num = (typical * volume).cumsum()
            vwap_den = volume.cumsum()
            vwap_ser = vwap_num / vwap_den
            suite.vwap = safe_float(vwap_ser.iloc[-1])

        # ── VOLUME ────────────────────────────────────────────────
        if len(volume) >= 20:
            suite.volume_sma = safe_float(volume.rolling(20).mean().iloc[-1])
            if suite.volume_sma and suite.volume_sma > 0:
                suite.volume_ratio = safe_float(volume.iloc[-1] / suite.volume_sma)

        # ── OBV ───────────────────────────────────────────────────
        obv = [0.0]
        for i in range(1, len(close)):
            if close.iloc[i] > close.iloc[i-1]:  obv.append(obv[-1] + volume.iloc[i])
            elif close.iloc[i] < close.iloc[i-1]: obv.append(obv[-1] - volume.iloc[i])
            else:                                  obv.append(obv[-1])
        suite.obv = safe_float(obv[-1])

        # ── SUPPORT / RESISTANCE ──────────────────────────────────
        levels = self._support_resistance(high, low, close)
        suite.support_1 = levels.get("s1")
        suite.support_2 = levels.get("s2")
        suite.resist_1  = levels.get("r1")
        suite.resist_2  = levels.get("r2")
        suite.pivot     = levels.get("pivot")

        # ── PATTERN DETECTION ─────────────────────────────────────
        suite.patterns = self._detect_patterns(df, price, suite)

        # ── COMPOSITE SIGNALS ─────────────────────────────────────
        suite.trend    = self._composite_trend(suite, price)
        suite.momentum = self._composite_momentum(suite)
        suite.overall_signal, suite.signal_strength = self._overall_signal(suite)
        suite.bias     = self._price_bias(suite, price)

        return suite

    # ── INDICATOR CALCULATIONS ────────────────────────────────────

    def _rsi(self, close: pd.Series, period: int = 14) -> Optional[float]:
        if len(close) < period + 1:
            return None
        delta  = close.diff()
        gain   = delta.clip(lower=0).rolling(period).mean()
        loss   = (-delta.clip(upper=0)).rolling(period).mean()
        rs     = gain / loss.replace(0, float('inf'))
        rsi    = 100 - (100 / (1 + rs))
        return safe_float(rsi.iloc[-1])

    def _atr(self, high: pd.Series, low: pd.Series, close: pd.Series, period: int = 14) -> Optional[float]:
        if len(close) < 2:
            return None
        prev_close = close.shift(1)
        tr = pd.concat([
            high - low,
            (high - prev_close).abs(),
            (low  - prev_close).abs(),
        ], axis=1).max(axis=1)
        return safe_float(tr.rolling(period).mean().iloc[-1])

    def _adx(self, high: pd.Series, low: pd.Series, close: pd.Series, period: int = 14) -> dict:
        if len(close) < period + 2:
            return {"adx": None, "plus_di": None, "minus_di": None}
        try:
            prev_high  = high.shift(1)
            prev_low   = low.shift(1)
            prev_close = close.shift(1)

            plus_dm  = (high - prev_high).clip(lower=0)
            minus_dm = (prev_low - low).clip(lower=0)
            plus_dm  = plus_dm.where(plus_dm > minus_dm, 0)
            minus_dm = minus_dm.where(minus_dm > plus_dm, 0)

            tr = pd.concat([
                high - low,
                (high - prev_close).abs(),
                (low  - prev_close).abs(),
            ], axis=1).max(axis=1)

            tr_smooth   = tr.rolling(period).sum()
            plus_smooth  = plus_dm.rolling(period).sum()
            minus_smooth = minus_dm.rolling(period).sum()

            plus_di  = 100 * plus_smooth  / tr_smooth.replace(0, float('inf'))
            minus_di = 100 * minus_smooth / tr_smooth.replace(0, float('inf'))
            dx       = 100 * (plus_di - minus_di).abs() / (plus_di + minus_di).replace(0, float('inf'))
            adx      = dx.rolling(period).mean()

            return {
                "adx":      safe_float(adx.iloc[-1]),
                "plus_di":  safe_float(plus_di.iloc[-1]),
                "minus_di": safe_float(minus_di.iloc[-1]),
            }
        except Exception:
            return {"adx": None, "plus_di": None, "minus_di": None}

    def _stochastic(
        self, high: pd.Series, low: pd.Series, close: pd.Series,
        k_period: int = 14, d_period: int = 3,
    ) -> dict:
        if len(close) < k_period:
            return {"k": None, "d": None}
        low_min  = low.rolling(k_period).min()
        high_max = high.rolling(k_period).max()
        diff     = high_max - low_min
        k        = 100 * (close - low_min) / diff.replace(0, float('inf'))
        d        = k.rolling(d_period).mean()
        return {"k": safe_float(k.iloc[-1]), "d": safe_float(d.iloc[-1])}

    def _support_resistance(self, high: pd.Series, low: pd.Series, close: pd.Series) -> dict:
        """Classic pivot point levels."""
        if len(close) < 2:
            return {}
        prev_high  = float(high.iloc[-2])
        prev_low   = float(low.iloc[-2])
        prev_close = float(close.iloc[-2])
        pivot = (prev_high + prev_low + prev_close) / 3
        return {
            "pivot": safe_float(pivot),
            "r1":    safe_float(2 * pivot - prev_low),
            "r2":    safe_float(pivot + (prev_high - prev_low)),
            "s1":    safe_float(2 * pivot - prev_high),
            "s2":    safe_float(pivot - (prev_high - prev_low)),
        }

    def _detect_patterns(self, df: pd.DataFrame, price: float, suite: TechnicalSuite) -> list[str]:
        patterns = []
        close    = df["close"].astype(float)
        n        = len(close)
        if n < 5:
            return patterns

        # Doji (price barely moved)
        body_pct = abs(df["close"].iloc[-1] - df["open"].iloc[-1]) / df["close"].iloc[-1] * 100 if "open" in df.columns else 1.0
        if body_pct < 0.1:
            patterns.append("doji")

        # Bullish engulfing
        if n >= 2 and "open" in df.columns:
            prev_body = df["close"].iloc[-2] - df["open"].iloc[-2]
            curr_body = df["close"].iloc[-1] - df["open"].iloc[-1]
            if prev_body < 0 and curr_body > 0 and abs(curr_body) > abs(prev_body):
                patterns.append("bullish_engulfing")
            elif prev_body > 0 and curr_body < 0 and abs(curr_body) > abs(prev_body):
                patterns.append("bearish_engulfing")

        # Bollinger Band squeeze
        if suite.bb_width is not None and suite.bb_width < 2.0:
            patterns.append("bb_squeeze")

        # Price at key MA confluence
        if suite.sma_50 and abs(price - suite.sma_50) / price < 0.005:
            patterns.append("at_sma50")
        if suite.ema_200 and abs(price - suite.ema_200) / price < 0.005:
            patterns.append("at_ema200_key_level")

        # Golden/Death cross (simple check)
        if suite.sma_50 and suite.sma_200:
            if suite.sma_50 > suite.sma_200:
                patterns.append("golden_cross_formation")
            else:
                patterns.append("death_cross_formation")

        # Overbought/Oversold with divergence hint
        if suite.rsi_14 and suite.rsi_14 > 70 and suite.macd_hist and suite.macd_hist < 0:
            patterns.append("bearish_divergence_hint")
        if suite.rsi_14 and suite.rsi_14 < 30 and suite.macd_hist and suite.macd_hist > 0:
            patterns.append("bullish_divergence_hint")

        return patterns

    def _composite_trend(self, suite: TechnicalSuite, price: float) -> str:
        score = 0
        checks = 0
        if suite.sma_20  and price > suite.sma_20:  score += 1; checks += 1
        if suite.sma_50  and price > suite.sma_50:  score += 1; checks += 1
        if suite.sma_200 and price > suite.sma_200: score += 2; checks += 2
        if suite.ema_21  and price > suite.ema_21:  score += 1; checks += 1
        if suite.plus_di and suite.minus_di and suite.plus_di > suite.minus_di: score += 1; checks += 1
        if checks == 0: return "neutral"
        ratio = score / checks
        return "strong_uptrend" if ratio >= 0.8 else "uptrend" if ratio >= 0.6 else "downtrend" if ratio <= 0.3 else "ranging"

    def _composite_momentum(self, suite: TechnicalSuite) -> str:
        score = 0; checks = 0
        if suite.rsi_14:
            checks += 1
            if suite.rsi_14 > 55: score += 1
            elif suite.rsi_14 < 45: score -= 1
        if suite.macd_hist:
            checks += 1
            if suite.macd_hist > 0: score += 1
            else: score -= 1
        if suite.stoch_k:
            checks += 1
            if suite.stoch_k > 50: score += 1
            else: score -= 1
        if checks == 0: return "neutral"
        ratio = score / checks
        return "strong_bullish" if ratio >= 0.7 else "bullish" if ratio > 0.2 else "bearish" if ratio < -0.2 else "neutral"

    def _overall_signal(self, suite: TechnicalSuite) -> tuple[str, float]:
        bull = 0; bear = 0
        if suite.trend in ("strong_uptrend","uptrend"):   bull += 2
        elif suite.trend in ("downtrend",):                bear += 2
        if suite.momentum in ("strong_bullish","bullish"): bull += 1
        elif suite.momentum in ("bearish",):               bear += 1
        if suite.rsi_signal == "oversold":                 bull += 1
        elif suite.rsi_signal == "overbought":             bear += 1
        if suite.macd_cross == "bullish_cross":            bull += 2
        elif suite.macd_cross == "bearish_cross":          bear += 2

        total = bull + bear
        if total == 0: return "neutral", 50.0
        bull_pct = bull / total * 100
        if bull_pct >= 70:   return "strong_buy",  bull_pct
        if bull_pct >= 55:   return "buy",          bull_pct
        if bull_pct <= 30:   return "strong_sell",  100 - bull_pct
        if bull_pct <= 45:   return "sell",         100 - bull_pct
        return "neutral", 50.0

    def _price_bias(self, suite: TechnicalSuite, price: float) -> str:
        if suite.overall_signal in ("strong_buy",): return "bullish"
        if suite.overall_signal in ("buy",):        return "slightly_bullish"
        if suite.overall_signal in ("strong_sell",): return "bearish"
        if suite.overall_signal in ("sell",):       return "slightly_bearish"
        return "neutral"
