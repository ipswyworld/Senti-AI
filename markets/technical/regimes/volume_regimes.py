# markets/technical/regimes/volume_regimes.py
#
# Volume Regimes Detector (relative volume index, volume-volatility relationships)

import numpy as np
import pandas as pd
from typing import Dict, Any

class VolumeRegimeDetector:
    def __init__(self, period: int = 20):
        self.period = period

    def detect_regime(self, df: pd.DataFrame) -> Dict[str, Any]:
        """
        Classify the volume regime based on relative volume and rolling volatility.
        """
        if df is None or len(df) < self.period:
            return {
                "volume_regime": "unknown",
                "relative_volume": 1.0,
                "annualized_volatility": 0.0,
                "volatility_volume_correlation": 0.0,
                "description": "Insufficient data to detect volume regime"
            }
        
        volume = df["volume"].astype(float)
        close = df["close"].astype(float)
        
        vol_sma = volume.rolling(self.period).mean()
        latest_vol = volume.iloc[-1]
        latest_sma = vol_sma.iloc[-1]
        
        relative_volume = latest_vol / latest_sma if latest_sma > 0 else 1.0
        
        # Calculate Rolling Volatility (annualized)
        log_returns = np.log(close / close.shift(1))
        rolling_vol = log_returns.rolling(self.period).std() * np.sqrt(252)
        latest_volatility = rolling_vol.iloc[-1]
        if pd.isna(latest_volatility) or np.isinf(latest_volatility):
            latest_volatility = 0.0
            
        if relative_volume > 1.5:
            vol_regime = "high_volume"
        elif relative_volume < 0.6:
            vol_regime = "low_volume"
        else:
            vol_regime = "normal_volume"
            
        # Volatility-Volume Correlation
        vol_corr = log_returns.abs().rolling(self.period).corr(volume)
        latest_corr = vol_corr.iloc[-1]
        if pd.isna(latest_corr) or np.isinf(latest_corr):
            latest_corr = 0.0
            
        return {
            "relative_volume": round(relative_volume, 3),
            "volume_regime": vol_regime,
            "annualized_volatility": round(latest_volatility, 4),
            "volatility_volume_correlation": round(latest_corr, 4),
            "description": f"Volume regime is {vol_regime} with relative volume of {relative_volume:.2f}x average. Annualized volatility is {latest_volatility*100:.2f}%."
        }
