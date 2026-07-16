# markets/risk/drawdown/drawdown.py
#
# Drawdown Calculator (Max Drawdown, drawdown duration, Ulcer Index)

import numpy as np
import pandas as pd
from typing import Dict, Any

class DrawdownCalculator:
    def __init__(self):
        pass

    def calculate_drawdown_metrics(self, equity_curve: pd.Series) -> Dict[str, Any]:
        """
        Calculate drawdown metrics: max drawdown, max drawdown duration, and Ulcer Index.
        """
        if equity_curve.empty:
            return {
                "max_drawdown_pct": 0.0,
                "max_drawdown_ratio": 0.0,
                "max_duration_periods": 0,
                "ulcer_index": 0.0,
                "current_drawdown_pct": 0.0
            }
            
        peaks = equity_curve.cummax()
        drawdowns = (equity_curve - peaks) / peaks
        max_dd = float(drawdowns.min())
        
        # Durations calculation
        durations = []
        current_dur = 0
        for val in (drawdowns < 0):
            if val:
                current_dur += 1
            else:
                if current_dur > 0:
                    durations.append(current_dur)
                    current_dur = 0
        if current_dur > 0:
            durations.append(current_dur)
            
        max_dur = max(durations) if durations else 0
        
        # Ulcer Index (quadratic mean of drawdown percentages)
        ui = np.sqrt((drawdowns ** 2).mean())
        if pd.isna(ui) or np.isinf(ui):
            ui = 0.0
            
        return {
            "max_drawdown_pct": round(max_dd * 100.0, 2),
            "max_drawdown_ratio": round(max_dd, 4),
            "max_duration_periods": int(max_dur),
            "ulcer_index": round(float(ui), 4),
            "current_drawdown_pct": round(float(drawdowns.iloc[-1]) * 100.0, 2)
        }
