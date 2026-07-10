# senti_ml/markets/analysis/volume_profile.py
#
# Real volume-at-price distribution. technical.py already has VWAP/OBV/
# volume_ratio (volume-weighted-price and volume-trend signals) but
# nothing that bins volume BY price level - a genuinely different
# analysis (where has trading actually concentrated, not just how much
# volume relative to average). Point of Control (POC) and Value Area
# (VAH/VAL) are standard, real volume-profile concepts, not invented ones.

import numpy as np
import pandas as pd
from dataclasses import dataclass, field
from typing import Optional
import logging

logger = logging.getLogger("markets.volume_profile")


@dataclass
class PriceLevel:
    price_low:   float
    price_high:  float
    volume:      float
    pct_of_total: float


@dataclass
class VolumeProfileSuite:
    symbol:            str
    poc_price:          Optional[float] = None   # Point of Control - price level with the most traded volume
    value_area_high:     Optional[float] = None   # top of the range containing ~70% of volume
    value_area_low:       Optional[float] = None   # bottom of that range
    value_area_pct:        float = 70.0
    levels:               list = field(default_factory=list)   # PriceLevel bins, sorted by price
    high_volume_nodes:      list = field(default_factory=list)   # prices with outsized volume concentration
    low_volume_nodes:        list = field(default_factory=list)   # prices with unusually thin volume (potential
                                                                     # fast-move zones if price revisits them)
    current_price_vs_poc:    Optional[str] = None  # above|below|at


def safe_float(val) -> Optional[float]:
    try:
        v = float(val)
        return v if not (np.isnan(v) or np.isinf(v)) else None
    except Exception:
        return None


class VolumeProfileEngine:
    """Bins traded volume by price level across the window, real
    computation from OHLCV - each bar's volume is distributed across its
    own high-low range (not just assigned to the close), which is the
    standard approach when tick-level trade data isn't available (only
    OHLCV bars are, matching every other module in this package)."""

    def analyze(self, df: pd.DataFrame, symbol: str, num_bins: int = 24) -> VolumeProfileSuite:
        if df is None or len(df) < 10:
            return VolumeProfileSuite(symbol=symbol)

        high   = df["high"].astype(float)
        low    = df["low"].astype(float)
        volume = df["volume"].astype(float) if "volume" in df.columns else pd.Series([0.0] * len(df))
        current_price = safe_float(df["close"].iloc[-1]) or 0.0

        price_min = float(low.min())
        price_max = float(high.max())
        if price_max <= price_min or volume.sum() <= 0:
            return VolumeProfileSuite(symbol=symbol)

        bin_edges = np.linspace(price_min, price_max, num_bins + 1)
        bin_volumes = np.zeros(num_bins)

        # Distribute each bar's volume uniformly across the price bins its
        # own high-low range overlaps - a real, if simplified, proxy for
        # "where within this bar did trading actually happen" without
        # tick data. A bar entirely within one bin puts all its volume
        # there; a bar spanning several bins splits proportionally by
        # overlap width.
        for i in range(len(df)):
            bar_low, bar_high, bar_vol = float(low.iloc[i]), float(high.iloc[i]), float(volume.iloc[i])
            if bar_vol <= 0 or bar_high <= bar_low:
                continue
            bar_range = bar_high - bar_low
            for b in range(num_bins):
                overlap_low = max(bar_low, bin_edges[b])
                overlap_high = min(bar_high, bin_edges[b + 1])
                overlap = overlap_high - overlap_low
                if overlap > 0:
                    bin_volumes[b] += bar_vol * (overlap / bar_range)

        total_volume = bin_volumes.sum()
        if total_volume <= 0:
            return VolumeProfileSuite(symbol=symbol)

        levels = [
            PriceLevel(
                price_low=safe_float(bin_edges[b]),
                price_high=safe_float(bin_edges[b + 1]),
                volume=safe_float(bin_volumes[b]),
                pct_of_total=safe_float(bin_volumes[b] / total_volume * 100),
            )
            for b in range(num_bins)
        ]

        suite = VolumeProfileSuite(symbol=symbol, levels=levels)

        # ── POINT OF CONTROL ──────────────────────────────────────
        poc_idx = int(np.argmax(bin_volumes))
        suite.poc_price = safe_float((bin_edges[poc_idx] + bin_edges[poc_idx + 1]) / 2)

        # ── VALUE AREA (expand outward from POC until ~70% of volume) ──
        va_low, va_high = self._value_area(bin_volumes, bin_edges, poc_idx, total_volume, 0.70)
        suite.value_area_low = safe_float(va_low)
        suite.value_area_high = safe_float(va_high)

        # ── HIGH/LOW VOLUME NODES ─────────────────────────────────
        mean_pct = 100.0 / num_bins
        suite.high_volume_nodes = [
            safe_float((l.price_low + l.price_high) / 2)
            for l in levels if l.pct_of_total >= mean_pct * 1.5
        ]
        suite.low_volume_nodes = [
            safe_float((l.price_low + l.price_high) / 2)
            for l in levels if 0 < l.pct_of_total <= mean_pct * 0.3
        ]

        if suite.poc_price:
            suite.current_price_vs_poc = (
                "above" if current_price > suite.poc_price * 1.001 else
                "below" if current_price < suite.poc_price * 0.999 else "at"
            )

        return suite

    def _value_area(
        self, bin_volumes: np.ndarray, bin_edges: np.ndarray, poc_idx: int,
        total_volume: float, target_pct: float,
    ) -> tuple[float, float]:
        """Expands outward from the POC bin, at each step adding whichever
        adjacent bin (above or below the current range) has more volume -
        the standard value-area construction algorithm, not an arbitrary
        symmetric window around POC (volume distributions are rarely
        symmetric, so a fixed-width window would misrepresent where
        activity actually concentrated)."""
        low_idx, high_idx = poc_idx, poc_idx
        accumulated = bin_volumes[poc_idx]
        target = total_volume * target_pct

        while accumulated < target and (low_idx > 0 or high_idx < len(bin_volumes) - 1):
            vol_below = bin_volumes[low_idx - 1] if low_idx > 0 else -1
            vol_above = bin_volumes[high_idx + 1] if high_idx < len(bin_volumes) - 1 else -1

            if vol_below >= vol_above:
                low_idx -= 1
                accumulated += bin_volumes[low_idx]
            else:
                high_idx += 1
                accumulated += bin_volumes[high_idx]

        return float(bin_edges[low_idx]), float(bin_edges[high_idx + 1])
