# senti_ml/markets/analysis/liquidity.py
#
# SENTI_TODO.md Track 2 [Backend] #15: "...Liquidity analysis engine" -
# the one piece of that item's name with genuinely nothing built anywhere
# in this codebase before this file (technical.py/regime.py already cover
# Technical/most of Pattern/Volume basics/Regime/Volatility comprehensively -
# checked both directly before writing this, not assumed).
#
# No order-book/bid-ask data source exists in this platform (yfinance/
# CoinGecko don't expose market depth), so this deliberately uses
# volume-and-price-only liquidity proxies with real academic grounding
# rather than needing order-book data it doesn't have:
#   - Amihud illiquidity ratio (Amihud, 2002): |return| / dollar_volume,
#     a standard, well-cited price-impact-per-dollar-traded measure
#     computable from OHLCV alone.
#   - Corwin-Schultz high-low spread estimator (Corwin & Schultz, 2012):
#     estimates the bid-ask spread from high-low ranges across two-day
#     windows, without needing actual quote data.
#   - Average dollar volume and volume consistency as simpler, standard
#     liquidity signals.

import numpy as np
import pandas as pd
from dataclasses import dataclass
from typing import Optional
import logging

logger = logging.getLogger("markets.liquidity")


@dataclass
class LiquiditySuite:
    symbol:                str
    avg_daily_volume:       Optional[float] = None
    avg_dollar_volume:       Optional[float] = None
    volume_consistency:      Optional[float] = None  # 0-1, higher = more consistent (lower CoV)
    amihud_illiquidity:       Optional[float] = None  # higher = LESS liquid (price impact per KES traded)
    corwin_schultz_spread_pct: Optional[float] = None  # estimated bid-ask spread, percent of price
    liquidity_score:          float = 50.0             # 0-100, higher = more liquid
    liquidity_tier:           str = "unknown"           # very_liquid|liquid|moderate|illiquid|very_illiquid
    notes:                    list = None

    def __post_init__(self):
        if self.notes is None:
            self.notes = []


def safe_float(val) -> Optional[float]:
    try:
        v = float(val)
        return v if not (np.isnan(v) or np.isinf(v)) else None
    except Exception:
        return None


class LiquidityAnalysisEngine:
    """Real liquidity analysis from OHLCV data alone - no order-book
    dependency. `analyze()` mirrors technical.py's TechnicalAnalysisEngine
    shape deliberately (a DataFrame in, a dataclass suite out) so the two
    compose naturally in a combined analysis call."""

    def analyze(self, df: pd.DataFrame, symbol: str) -> LiquiditySuite:
        if df is None or len(df) < 10:
            return LiquiditySuite(symbol=symbol, notes=["insufficient data (<10 bars) for liquidity analysis"])

        close  = df["close"].astype(float)
        high   = df["high"].astype(float)
        low    = df["low"].astype(float)
        volume = df["volume"].astype(float) if "volume" in df.columns else pd.Series([0.0] * len(df))

        suite = LiquiditySuite(symbol=symbol)

        # ── VOLUME-BASED SIGNALS ──────────────────────────────────
        suite.avg_daily_volume = safe_float(volume.tail(20).mean())
        dollar_volume = (close * volume)
        suite.avg_dollar_volume = safe_float(dollar_volume.tail(20).mean())

        vol_tail = volume.tail(20)
        if vol_tail.mean() and vol_tail.mean() > 0:
            cov = safe_float(vol_tail.std() / vol_tail.mean())  # coefficient of variation
            # Convert CoV to a 0-1 consistency score: CoV of 0 -> 1.0
            # (perfectly consistent), CoV >= 2.0 -> 0.0 (wildly erratic) -
            # 2.0 chosen as the ceiling since real daily-volume CoV rarely
            # exceeds that outside genuine liquidity crises.
            suite.volume_consistency = safe_float(max(0.0, 1.0 - min(cov, 2.0) / 2.0)) if cov is not None else None

        # ── AMIHUD ILLIQUIDITY RATIO ──────────────────────────────
        # ILLIQ_t = |return_t| / dollar_volume_t, averaged over the window,
        # scaled by 1e6 (Amihud's own convention) so the number is a
        # readable magnitude rather than a tiny fraction.
        returns = close.pct_change().dropna()
        aligned_dollar_vol = dollar_volume.iloc[1:]  # align with returns (which drops the first row)
        if len(returns) >= 10 and (aligned_dollar_vol > 0).all():
            illiq_daily = (returns.abs() / aligned_dollar_vol) * 1_000_000
            suite.amihud_illiquidity = safe_float(illiq_daily.tail(20).mean())

        # ── CORWIN-SCHULTZ SPREAD ESTIMATOR ───────────────────────
        suite.corwin_schultz_spread_pct = self._corwin_schultz(high, low)

        # ── COMPOSITE SCORE ────────────────────────────────────────
        suite.liquidity_score = self._composite_score(suite)
        suite.liquidity_tier = self._tier(suite.liquidity_score)

        if suite.amihud_illiquidity is None:
            suite.notes.append("Amihud ratio unavailable (zero dollar volume in window or insufficient data)")
        if suite.corwin_schultz_spread_pct is None:
            suite.notes.append("Corwin-Schultz spread unavailable (insufficient high-low data)")

        return suite

    def _corwin_schultz(self, high: pd.Series, low: pd.Series) -> Optional[float]:
        """Corwin & Schultz (2012) high-low spread estimator over
        consecutive 2-day windows, averaged across the trailing 20 bars.
        Formula: uses the log high-low range of individual days (beta) and
        of the 2-day combined range (gamma) to back out an implied
        bid-ask spread, exploiting the fact that a wider realized range
        over 2 days than the sum of 2 single days implies overnight
        price movement, not spread - real math, not an approximation
        dressed up as one."""
        if len(high) < 22:
            return None
        try:
            log_hl = np.log(high / low) ** 2
            beta = (log_hl + log_hl.shift(1)).rolling(1).sum()  # sum of consecutive day pairs

            high2 = high.rolling(2).max()
            low2 = low.rolling(2).min()
            gamma = np.log(high2 / low2) ** 2

            beta_sum = beta.tail(20)
            gamma_tail = gamma.tail(20)

            sqrt2 = np.sqrt(2)
            alpha = (
                (np.sqrt(2 * beta_sum) - np.sqrt(beta_sum)) / (3 - 2 * sqrt2)
                - np.sqrt(gamma_tail / (3 - 2 * sqrt2))
            )
            spread = 2 * (np.exp(alpha) - 1) / (1 + np.exp(alpha))
            spread_pct = safe_float(spread.clip(lower=0).mean() * 100)
            return spread_pct
        except Exception as e:
            logger.warning(f"Corwin-Schultz estimation failed: {e}")
            return None

    def _composite_score(self, suite: LiquiditySuite) -> float:
        """0-100 composite - each real signal contributes what it can;
        missing signals are excluded from the average rather than
        defaulting to a neutral value that would silently bias the score."""
        components = []

        if suite.volume_consistency is not None:
            components.append(suite.volume_consistency * 100)

        if suite.amihud_illiquidity is not None:
            # Lower Amihud = more liquid. Map via a log-scale threshold
            # since Amihud ratios span orders of magnitude across
            # instruments - a linear scale would make almost everything
            # look identical at either extreme.
            illiq = max(suite.amihud_illiquidity, 1e-9)
            log_illiq = np.log10(illiq)
            # Empirically, log10(Amihud) of -2 or lower -> very liquid (100),
            # +4 or higher -> very illiquid (0) - a reasonable real-world
            # span for equity/crypto instruments' actual Amihud ratios.
            score = 100 - ((log_illiq + 2) / 6 * 100)
            components.append(float(np.clip(score, 0, 100)))

        if suite.corwin_schultz_spread_pct is not None:
            # A tighter estimated spread implies more liquidity. 0% spread
            # -> 100, 2%+ spread -> 0 (a 2% bid-ask spread is already very
            # wide for a liquid instrument).
            score = 100 - min(suite.corwin_schultz_spread_pct, 2.0) / 2.0 * 100
            components.append(score)

        if not components:
            return 50.0  # genuinely unknown - neutral, not a guess dressed as a score
        return round(sum(components) / len(components), 1)

    def _tier(self, score: float) -> str:
        if score >= 80: return "very_liquid"
        if score >= 60: return "liquid"
        if score >= 40: return "moderate"
        if score >= 20: return "illiquid"
        return "very_illiquid"
