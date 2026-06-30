# senti_ml/markets/strategy/library.py
# Rule-based strategy library — deterministic, auditable, ML confidence overlay

import pandas as pd
import numpy as np
from dataclasses import dataclass
from typing import Optional, Tuple
import logging

logger = logging.getLogger("markets.strategy_library")

# Signal return type: (direction, stop_loss_pct, take_profit_pct) or None
SignalType = Optional[Tuple[str, float, float]]


class StrategyLibrary:
    """
    Collection of rule-based trading strategies.
    Each strategy is a callable that takes a DataFrame
    and returns (direction, sl_pct, tp_pct) or None.
    """

    # ── MOMENTUM STRATEGIES ───────────────────────────────────────

    @staticmethod
    def momentum_ma_crossover(df: pd.DataFrame) -> SignalType:
        """
        Classic dual MA crossover.
        Long: fast MA crosses above slow MA + RSI > 50.
        Short: fast MA crosses below slow MA + RSI < 50.
        """
        if len(df) < 55:
            return None
        close  = df["close"].astype(float)
        fast   = close.ewm(span=21, adjust=False).mean()
        slow   = close.ewm(span=50, adjust=False).mean()
        delta  = close.diff()
        gain   = delta.clip(lower=0).rolling(14).mean()
        loss   = (-delta.clip(upper=0)).rolling(14).mean()
        rs     = gain / loss.replace(0, float("inf"))
        rsi    = 100 - (100 / (1 + rs))

        prev_fast  = float(fast.iloc[-2])
        curr_fast  = float(fast.iloc[-1])
        prev_slow  = float(slow.iloc[-2])
        curr_slow  = float(slow.iloc[-1])
        curr_rsi   = float(rsi.iloc[-1])
        price      = float(close.iloc[-1])

        if prev_fast < prev_slow and curr_fast > curr_slow and curr_rsi > 50:
            return ("long",  0.025, 0.05)  # 2.5% stop, 5% target
        if prev_fast > prev_slow and curr_fast < curr_slow and curr_rsi < 50:
            return ("short", 0.025, 0.05)
        return None

    @staticmethod
    def momentum_breakout(df: pd.DataFrame) -> SignalType:
        """
        20-day high/low breakout with volume confirmation.
        """
        if len(df) < 22:
            return None
        close  = df["close"].astype(float)
        high   = df["high"].astype(float)
        low    = df["low"].astype(float)
        volume = df["volume"].astype(float) if "volume" in df.columns else pd.Series([1]*len(df))

        high_20   = high.rolling(20).max().iloc[-2]  # Exclude current bar
        low_20    = low.rolling(20).min().iloc[-2]
        vol_20    = volume.rolling(20).mean().iloc[-1]
        curr_close= float(close.iloc[-1])
        curr_vol  = float(volume.iloc[-1])

        vol_confirm = curr_vol > vol_20 * 1.5

        if curr_close > float(high_20) and vol_confirm:
            return ("long",  0.02, 0.06)
        if curr_close < float(low_20) and vol_confirm:
            return ("short", 0.02, 0.06)
        return None

    @staticmethod
    def rsi_momentum(df: pd.DataFrame) -> SignalType:
        """
        RSI momentum: enter when RSI crosses 50 in trending market.
        """
        if len(df) < 30:
            return None
        close  = df["close"].astype(float)
        delta  = close.diff()
        gain   = delta.clip(lower=0).rolling(14).mean()
        loss   = (-delta.clip(upper=0)).rolling(14).mean()
        rs     = gain / loss.replace(0, float("inf"))
        rsi    = 100 - (100 / (1 + rs))
        sma50  = close.rolling(50).mean() if len(close) >= 50 else close.rolling(len(close)//2).mean()

        prev_rsi = float(rsi.iloc[-2])
        curr_rsi = float(rsi.iloc[-1])
        price    = float(close.iloc[-1])
        trend_up = price > float(sma50.iloc[-1])

        if prev_rsi < 50 and curr_rsi > 50 and trend_up:
            return ("long",  0.03, 0.09)
        if prev_rsi > 50 and curr_rsi < 50 and not trend_up:
            return ("short", 0.03, 0.09)
        return None

    # ── MEAN REVERSION STRATEGIES ─────────────────────────────────

    @staticmethod
    def bollinger_mean_reversion(df: pd.DataFrame) -> SignalType:
        """
        Bollinger Band mean reversion.
        Long: price touches lower band, RSI oversold.
        Short: price touches upper band, RSI overbought.
        """
        if len(df) < 22:
            return None
        close  = df["close"].astype(float)
        sma20  = close.rolling(20).mean()
        std20  = close.rolling(20).std()
        upper  = sma20 + 2 * std20
        lower  = sma20 - 2 * std20

        delta  = close.diff()
        gain   = delta.clip(lower=0).rolling(14).mean()
        loss   = (-delta.clip(upper=0)).rolling(14).mean()
        rs     = gain / loss.replace(0, float("inf"))
        rsi    = 100 - (100 / (1 + rs))

        price    = float(close.iloc[-1])
        rsi_now  = float(rsi.iloc[-1])
        bb_up    = float(upper.iloc[-1])
        bb_lo    = float(lower.iloc[-1])
        bb_mid   = float(sma20.iloc[-1])

        if price < bb_lo and rsi_now < 35:
            return ("long",  0.02, 0.04)   # target mean (BB midline)
        if price > bb_up and rsi_now > 65:
            return ("short", 0.02, 0.04)
        return None

    @staticmethod
    def rsi_oversold_reversion(df: pd.DataFrame) -> SignalType:
        """
        Classic RSI oversold/overbought mean reversion.
        Only valid in ranging markets (ADX < 25).
        """
        if len(df) < 30:
            return None
        close  = df["close"].astype(float)
        high   = df["high"].astype(float)
        low    = df["low"].astype(float)

        delta  = close.diff()
        gain   = delta.clip(lower=0).rolling(14).mean()
        loss   = (-delta.clip(upper=0)).rolling(14).mean()
        rsi    = 100 - (100 / (1 + gain / loss.replace(0, float("inf"))))

        # ADX
        prev_close = close.shift(1)
        tr     = pd.concat([high-low, (high-prev_close).abs(), (low-prev_close).abs()], axis=1).max(axis=1)
        atr    = tr.rolling(14).mean()
        plus_dm= (high-high.shift()).clip(lower=0)
        minus_dm=(low.shift()-low).clip(lower=0)
        plus_di = 100 * plus_dm.rolling(14).sum() / (tr.rolling(14).sum() + 1e-9)
        minus_di= 100 * minus_dm.rolling(14).sum() / (tr.rolling(14).sum() + 1e-9)
        dx     = 100 * (plus_di - minus_di).abs() / (plus_di + minus_di + 1e-9)
        adx    = dx.rolling(14).mean()

        curr_rsi = float(rsi.iloc[-1])
        curr_adx = float(adx.iloc[-1]) if not pd.isna(adx.iloc[-1]) else 30

        # Only in ranging market
        if curr_adx > 25:
            return None

        if curr_rsi < 25:
            return ("long",  0.015, 0.035)
        if curr_rsi > 75:
            return ("short", 0.015, 0.035)
        return None

    # ── EVENT-DRIVEN ──────────────────────────────────────────────

    @staticmethod
    def gap_fill(df: pd.DataFrame) -> SignalType:
        """
        Gap fill strategy: large gap down is filled most of the time.
        """
        if len(df) < 3 or "open" not in df.columns:
            return None
        prev_close = float(df["close"].iloc[-2])
        curr_open  = float(df["open"].iloc[-1])
        curr_close = float(df["close"].iloc[-1])
        gap_pct    = (curr_open - prev_close) / prev_close

        if gap_pct < -0.02:  # Gap down > 2%
            return ("long",  0.01, 0.015)  # Fill 75% of gap
        if gap_pct > 0.02:   # Gap up > 2%
            return ("short", 0.01, 0.015)
        return None

    # ── VOLATILITY STRATEGIES ─────────────────────────────────────

    @staticmethod
    def bb_squeeze_breakout(df: pd.DataFrame) -> SignalType:
        """
        Bollinger Band squeeze: after compression, break the range.
        """
        if len(df) < 25:
            return None
        close  = df["close"].astype(float)
        sma20  = close.rolling(20).mean()
        std20  = close.rolling(20).std()
        upper  = sma20 + 2 * std20
        lower  = sma20 - 2 * std20
        bb_width = (upper - lower) / sma20

        # Squeeze: current width in lowest 20% of recent history
        recent_width = bb_width.rolling(20).min()
        curr_width   = float(bb_width.iloc[-1])
        hist_low     = float(recent_width.iloc[-1]) if not pd.isna(recent_width.iloc[-1]) else curr_width

        price        = float(close.iloc[-1])
        bb_mid       = float(sma20.iloc[-1])

        # Must be squeezing
        if curr_width > float(bb_width.rolling(20).quantile(0.25).iloc[-1] or curr_width):
            return None

        # Direction: price relative to midline
        if price > bb_mid:
            return ("long",  0.02, 0.06)
        return ("short", 0.02, 0.06)

    # ── STRATEGY REGISTRY ─────────────────────────────────────────

    @classmethod
    def get_all_strategies(cls) -> dict:
        return {
            "momentum_ma_crossover":    {"fn": cls.momentum_ma_crossover,    "type":"momentum",       "best_regimes":["trending","risk_on"],      "timeframes":["1d","4h"]},
            "momentum_breakout":        {"fn": cls.momentum_breakout,        "type":"breakout",       "best_regimes":["trending"],               "timeframes":["1d","4h","1h"]},
            "rsi_momentum":             {"fn": cls.rsi_momentum,             "type":"momentum",       "best_regimes":["trending"],               "timeframes":["1d","4h"]},
            "bollinger_mean_reversion": {"fn": cls.bollinger_mean_reversion, "type":"mean_reversion", "best_regimes":["ranging"],                "timeframes":["1d","4h"]},
            "rsi_oversold_reversion":   {"fn": cls.rsi_oversold_reversion,   "type":"mean_reversion", "best_regimes":["ranging"],                "timeframes":["1d"]},
            "gap_fill":                 {"fn": cls.gap_fill,                 "type":"event_driven",   "best_regimes":["trending","mixed"],        "timeframes":["1d"]},
            "bb_squeeze_breakout":      {"fn": cls.bb_squeeze_breakout,      "type":"volatility",     "best_regimes":["ranging","mixed"],         "timeframes":["1d","4h"]},
        }
