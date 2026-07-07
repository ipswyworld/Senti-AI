# senti_ml/markets/analysis/regime.py

import numpy as np
import pandas as pd
from dataclasses import dataclass
from typing import Optional
import logging

logger = logging.getLogger("markets.regime")


@dataclass
class RegimeState:
    symbol:        str
    timeframe:     str
    trend:         str    # strong_uptrend|uptrend|ranging|downtrend|strong_downtrend
    trend_strength:float  # 0-100
    vol_regime:    str    # low|normal|elevated|high|extreme
    realized_vol:  float  # annualized %
    market_regime: str    # risk_on|risk_off|mixed|crisis|recovery|trending|ranging
    session:       str    # asia|europe|us|overlap_eu_us|overlap_asia_eu|off_hours
    confidence:    float  # 0-100
    description:   str    = ""
    best_strategies:list  = None
    avoid_strategies:list = None


class RegimeDetector:
    """
    Market regime detection engine.
    Combines: trend detection (ADX+MA), volatility regime (realized vol),
    market regime (cross-asset context), session detection.
    """

    def detect(
        self,
        df:          pd.DataFrame,
        symbol:      str,
        timeframe:   str,
        vix:         Optional[float] = None,
        tech_suite   = None,
    ) -> RegimeState:
        close  = df["close"].astype(float)
        high   = df["high"].astype(float)
        low    = df["low"].astype(float)

        # ── TREND REGIME ──────────────────────────────────────────
        trend, trend_strength = self._detect_trend(close, high, low, tech_suite)

        # ── VOLATILITY REGIME ─────────────────────────────────────
        vol_regime, realized_vol = self._detect_volatility(close, vix)

        # ── MARKET REGIME ─────────────────────────────────────────
        market_regime = self._detect_market_regime(trend, vol_regime, vix)

        # ── SESSION ───────────────────────────────────────────────
        session = self._detect_session()

        # ── CONFIDENCE ────────────────────────────────────────────
        confidence = self._compute_confidence(len(df), vol_regime, trend_strength)

        # ── STRATEGY RECOMMENDATIONS ──────────────────────────────
        best, avoid = self._strategy_recommendations(trend, vol_regime, market_regime)

        # ── DESCRIPTION ───────────────────────────────────────────
        description = self._describe(trend, vol_regime, market_regime, session, vix)

        return RegimeState(
            symbol           = symbol,
            timeframe        = timeframe,
            trend            = trend,
            trend_strength   = trend_strength,
            vol_regime       = vol_regime,
            realized_vol     = realized_vol,
            market_regime    = market_regime,
            session          = session,
            confidence       = confidence,
            description      = description,
            best_strategies  = best,
            avoid_strategies = avoid,
        )

    def _detect_trend(
        self, close: pd.Series, high: pd.Series, low: pd.Series, tech_suite=None
    ) -> tuple[str, float]:
        if len(close) < 50:
            return "ranging", 50.0

        # Use tech suite if available (avoid recomputing)
        adx      = getattr(tech_suite, "adx_14",    None) if tech_suite else None
        plus_di  = getattr(tech_suite, "plus_di",   None) if tech_suite else None
        minus_di = getattr(tech_suite, "minus_di",  None) if tech_suite else None
        sma20    = getattr(tech_suite, "sma_20",    None) if tech_suite else None
        sma50    = getattr(tech_suite, "sma_50",    None) if tech_suite else None
        sma200   = getattr(tech_suite, "sma_200",   None) if tech_suite else None
        price    = float(close.iloc[-1])

        # Compute if not available
        if adx is None:
            sma20  = float(close.rolling(20).mean().iloc[-1])
            sma50  = float(close.rolling(50).mean().iloc[-1]) if len(close)>=50 else None
            sma200 = float(close.rolling(200).mean().iloc[-1]) if len(close)>=200 else None

        # Score trend direction
        ma_score = 0
        if sma20  and price > sma20:  ma_score += 1
        if sma50  and price > sma50:  ma_score += 1
        if sma200 and price > sma200: ma_score += 2

        ma_checks = (1 if sma20 else 0) + (1 if sma50 else 0) + (2 if sma200 else 0)
        ma_ratio  = ma_score / ma_checks if ma_checks > 0 else 0.5

        # ADX-based strength
        adx_strength = min(adx or 20, 60) / 60 * 100

        # DI direction
        bullish_di = (plus_di or 25) > (minus_di or 25)

        # Combine
        if (adx or 20) > 25:  # Trending
            if ma_ratio >= 0.6 and bullish_di:
                trend = "strong_uptrend" if (adx or 20) > 40 else "uptrend"
            elif ma_ratio <= 0.4 and not bullish_di:
                trend = "strong_downtrend" if (adx or 20) > 40 else "downtrend"
            else:
                trend = "ranging"
        else:  # Not trending
            trend = "ranging"

        return trend, adx_strength

    def _detect_volatility(
        self, close: pd.Series, vix: Optional[float] = None
    ) -> tuple[str, float]:
        if len(close) < 20:
            return "normal", 15.0

        # 20-day realized volatility (annualized)
        returns      = close.pct_change().dropna()
        daily_std    = float(returns.rolling(20).std().iloc[-1]) if len(returns) >= 20 else float(returns.std())
        realized_vol = daily_std * np.sqrt(252) * 100

        # VIX context (US market vol fear gauge)
        if vix:
            if vix > 40:   return "extreme",  realized_vol
            if vix > 25:   return "high",     realized_vol
            if vix > 18:   return "elevated", realized_vol
            if vix > 12:   return "normal",   realized_vol
            return "low", realized_vol

        # Fallback to realized vol thresholds
        if realized_vol > 60:  return "extreme",  realized_vol
        if realized_vol > 35:  return "high",     realized_vol
        if realized_vol > 20:  return "elevated", realized_vol
        if realized_vol > 10:  return "normal",   realized_vol
        return "low", realized_vol

    def _detect_market_regime(
        self, trend: str, vol_regime: str, vix: Optional[float]
    ) -> str:
        if vol_regime in ("extreme",) or (vix and vix > 40):
            return "crisis"
        if trend in ("strong_uptrend",) and vol_regime in ("low","normal"):
            return "risk_on"
        if trend in ("strong_downtrend",) and vol_regime in ("high","extreme"):
            return "risk_off"
        if vol_regime in ("elevated","high") and trend == "ranging":
            return "event_driven"
        if trend in ("uptrend","strong_uptrend"):
            return "trending"
        if trend == "ranging" and vol_regime in ("low","normal"):
            return "ranging"
        return "mixed"

    def _detect_session(self) -> str:
        from datetime import datetime, timezone
        from senti_ml.platform.chronos import Chronos
        now_utc = Chronos.utc_now().hour

        # UTC session hours
        asia_start,  asia_end  = 0,  9
        eu_start,    eu_end    = 7,  16
        us_start,    us_end    = 13, 22

        in_asia = asia_start <= now_utc < asia_end
        in_eu   = eu_start   <= now_utc < eu_end
        in_us   = us_start   <= now_utc < us_end

        if in_eu and in_us:   return "overlap_eu_us"    # Highest liquidity
        if in_asia and in_eu: return "overlap_asia_eu"
        if in_us:             return "us"
        if in_eu:             return "europe"
        if in_asia:           return "asia"
        return "off_hours"

    def _compute_confidence(
        self, n_bars: int, vol_regime: str, trend_strength: float
    ) -> float:
        base = min(n_bars / 200 * 100, 80)  # More data = more confidence, max 80
        if vol_regime == "extreme": base -= 20  # Less confidence in chaos
        if vol_regime == "low":     base += 10  # Clean trending = higher confidence
        return max(20, min(95, base))

    def _strategy_recommendations(
        self, trend: str, vol_regime: str, market_regime: str
    ) -> tuple[list, list]:
        best  = []
        avoid = []

        if market_regime == "trending" or trend in ("uptrend","strong_uptrend","downtrend","strong_downtrend"):
            best.extend(["momentum", "breakout", "trend_following"])
            avoid.extend(["mean_reversion"])

        if market_regime == "ranging" or trend == "ranging":
            best.extend(["mean_reversion", "range_trading"])
            avoid.extend(["momentum", "trend_following"])

        if vol_regime in ("elevated","high"):
            best.extend(["volatility_expansion"])
            avoid.extend(["carry"])

        if vol_regime == "extreme" or market_regime == "crisis":
            best.extend(["hedging", "safe_haven"])
            avoid.extend(["momentum", "breakout", "carry"])

        if market_regime == "event_driven":
            best.extend(["event_driven", "volatility_expansion"])
            avoid.extend(["carry", "mean_reversion"])

        return list(set(best)), list(set(avoid))

    def _describe(
        self, trend: str, vol_regime: str, market_regime: str, session: str, vix
    ) -> str:
        trend_desc = {
            "strong_uptrend":   "Strong bullish trend with clear directional bias",
            "uptrend":          "Moderate uptrend — bulls in control",
            "ranging":          "Market is consolidating with no clear direction",
            "downtrend":        "Moderate downtrend — bears in control",
            "strong_downtrend": "Strong bearish trend — aggressive selling pressure",
        }.get(trend, "Unclear trend")

        vol_desc = {
            "low":      "volatility compressed (conditions for breakout setup)",
            "normal":   "volatility in normal range",
            "elevated": "volatility elevated — widen stops accordingly",
            "high":     "high volatility — reduce position size",
            "extreme":  "EXTREME volatility — exercise maximum caution",
        }.get(vol_regime, "")

        vix_note = f" VIX at {vix:.1f}" if vix else ""
        session_note = f" Current session: {session.replace('_',' ')}."

        return f"{trend_desc}, {vol_desc}.{vix_note}{session_note}"
