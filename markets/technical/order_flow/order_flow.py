# markets/technical/order_flow/order_flow.py
#
# Order Flow Analyzer (CVD, bid-ask volume imbalance, spread impact)

import numpy as np
import pandas as pd
from typing import Dict, Any, List

class OrderFlowAnalyzer:
    def __init__(self):
        pass

    def calculate_cvd(self, trades_df: pd.DataFrame) -> pd.Series:
        """
        Calculate Cumulative Volume Delta (CVD) from tick data.
        trades_df columns must include: 'volume', 'side' ('buy' or 'sell')
        """
        if trades_df.empty or "volume" not in trades_df.columns or "side" not in trades_df.columns:
            return pd.Series(dtype=float)
        
        # Directional volume
        delta = trades_df["volume"].copy()
        is_sell = trades_df["side"].astype(str).str.lower().isin(["sell", "ask", "short", "-1", "-1.0"])
        delta.loc[is_sell] = -delta.loc[is_sell]
        return delta.cumsum()

    def calculate_book_imbalance(self, bids: List[Dict[str, float]], asks: List[Dict[str, float]], depth: int = 5) -> Dict[str, float]:
        """
        Calculate Bid-Ask Volume Imbalance from order book state.
        bids and asks lists contain dicts with 'price' and 'size' keys.
        """
        bid_vol = sum(float(b.get("size", b.get("volume", 0.0))) for b in bids[:depth])
        ask_vol = sum(float(a.get("size", a.get("volume", 0.0))) for a in asks[:depth])
        
        total_vol = bid_vol + ask_vol
        imbalance = (bid_vol - ask_vol) / total_vol if total_vol > 0.0 else 0.0
        
        return {
            "bid_volume": bid_vol,
            "ask_volume": ask_vol,
            "imbalance": imbalance,
            "depth_queried": min(depth, len(bids), len(asks))
        }

    def estimate_spread_impact(self, bid: float, ask: float) -> Dict[str, float]:
        """
        Calculate bid-ask spread and relative spread impact.
        """
        spread = ask - bid
        mid = (ask + bid) / 2.0
        relative_spread = spread / mid if mid > 0.0 else 0.0
        return {
            "absolute_spread": round(spread, 6),
            "relative_spread_bps": round(relative_spread * 10000.0, 2),
            "mid_price": round(mid, 6)
        }
