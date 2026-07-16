# markets/technical/chart_intelligence/chart_intel.py
#
# Chart Intelligence (Pivots, support/resistance zone clustering)

import numpy as np
import pandas as pd
from typing import List, Dict, Any

class ChartIntelligence:
    def __init__(self):
        pass

    def calculate_pivots(self, high: float, low: float, close: float) -> Dict[str, float]:
        """
        Classic Pivot Points.
        """
        pp = (high + low + close) / 3.0
        return {
            "pivot_point": round(pp, 4),
            "support_1": round(2.0 * pp - high, 4),
            "support_2": round(pp - (high - low), 4),
            "resistance_1": round(2.0 * pp - low, 4),
            "resistance_2": round(pp + (high - low), 4)
        }

    def detect_support_resistance_zones(self, df: pd.DataFrame, num_zones: int = 5) -> List[float]:
        """
        Detect support/resistance horizontal zones using price level histogram clustering.
        """
        if df is None or len(df) < 20:
            return []
        
        prices = pd.concat([df["high"], df["low"]]).astype(float)
        hist, bin_edges = np.histogram(prices, bins=20)
        
        peaks = []
        for i in range(1, len(hist) - 1):
            if hist[i] > hist[i - 1] and hist[i] > hist[i + 1]:
                peaks.append((bin_edges[i] + bin_edges[i + 1]) / 2.0)
                
        # Sort by peak frequency
        peaks.sort(key=lambda p: hist[min(np.digitize(p, bin_edges) - 1, len(hist) - 1)], reverse=True)
        return [round(p, 4) for p in peaks[:num_zones]]
