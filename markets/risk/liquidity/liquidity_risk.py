# markets/risk/liquidity/liquidity_risk.py
#
# Liquidity Risk Analyzer (Bid-ask spread, Amihud illiquidity, Days to Liquidate)

import numpy as np
import pandas as pd
from typing import Dict, Any

class LiquidityRiskAnalyzer:
    def __init__(self):
        pass

    def calculate_liquidity_risk(
        self, position_size: float, daily_volume: float, bid: float, ask: float,
        close_prices: pd.Series, volume_series: pd.Series, participation_rate: float = 0.10
    ) -> Dict[str, Any]:
        """
        Calculate liquidity risk including spread cost, Amihud illiquidity index,
        Days to Liquidate (DTL), and expected market impact cost.
        """
        mid = (bid + ask) / 2.0 if (bid + ask) > 0.0 else (close_prices.iloc[-1] if not close_prices.empty else 0.0)
        spread = ask - bid if (bid > 0.0 and ask > 0.0) else 0.0
        
        # Spread cost (half spread * position size)
        spread_cost = position_size * (spread / 2.0)
        
        # Days to Liquidate (DTL)
        avg_volume = volume_series.mean() if not volume_series.empty else daily_volume
        max_daily_liquidation = avg_volume * participation_rate if avg_volume > 0.0 else 1.0
        dtl = position_size / max_daily_liquidation if max_daily_liquidation > 0.0 else 1.0
        
        # Amihud Illiquidity Ratio (average of |R| / Vol) * 1e6
        amihud = 0.0
        if len(close_prices) >= 2 and not volume_series.empty:
            returns = close_prices.pct_change().abs()
            amihud_series = (returns / volume_series.replace(0, np.nan)) * 1e6
            amihud = amihud_series.dropna().mean()
            if pd.isna(amihud) or np.isinf(amihud):
                amihud = 0.0
                
        # Market impact cost estimate (slippage = Amihud * Position_Size * 1e-6)
        expected_impact = (amihud * position_size * 1e-6) * mid
        
        return {
            "spread_cost": round(spread_cost, 2),
            "spread_pct": round((spread / mid * 100.0) if mid > 0.0 else 0.0, 4),
            "days_to_liquidate": round(dtl, 2),
            "amihud_illiquidity_ratio": round(amihud, 6),
            "estimated_market_impact": round(expected_impact, 2),
            "total_liquidation_cost": round(spread_cost + expected_impact, 2)
        }
