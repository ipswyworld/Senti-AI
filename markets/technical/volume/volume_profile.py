# markets/technical/volume/volume_profile.py
#
# Volume Profile (POC, VAL, VAH calculations)

import numpy as np
import pandas as pd
from typing import Dict, Any

class VolumeProfileAnalyzer:
    def __init__(self, bins: int = 50):
        self.bins = bins

    def calculate_volume_profile(self, df: pd.DataFrame, value_area_pct: float = 0.70) -> Dict[str, Any]:
        """
        Calculate Point of Control (POC), Value Area High (VAH), and Value Area Low (VAL).
        """
        if df is None or len(df) == 0 or "volume" not in df.columns:
            return {"poc": 0.0, "val": 0.0, "vah": 0.0, "total_volume": 0.0}
            
        close = df["close"].astype(float)
        volume = df["volume"].astype(float)
        
        min_p = float(close.min())
        max_p = float(close.max())
        if min_p == max_p:
            return {"poc": min_p, "val": min_p, "vah": min_p, "total_volume": float(volume.sum())}
            
        price_bins = np.linspace(min_p, max_p, self.bins + 1)
        bin_volumes = np.zeros(self.bins)
        
        for i in range(len(df)):
            p = float(close.iloc[i])
            v = float(volume.iloc[i])
            bin_idx = min(int((p - min_p) / (max_p - min_p) * self.bins), self.bins - 1)
            bin_volumes[bin_idx] += v
            
        poc_idx = np.argmax(bin_volumes)
        poc = (price_bins[poc_idx] + price_bins[poc_idx + 1]) / 2.0
        
        total_volume = bin_volumes.sum()
        target_volume = total_volume * value_area_pct
        
        current_volume = bin_volumes[poc_idx]
        left_idx = poc_idx
        right_idx = poc_idx
        
        while current_volume < target_volume:
            if left_idx == 0 and right_idx == self.bins - 1:
                break
            
            left_vol = bin_volumes[left_idx - 1] if left_idx > 0 else 0.0
            right_vol = bin_volumes[right_idx + 1] if right_idx < self.bins - 1 else 0.0
            
            if left_vol >= right_vol:
                left_idx -= 1
                current_volume += left_vol
            else:
                right_idx += 1
                current_volume += right_vol
                
        val = float(price_bins[left_idx])
        vah = float(price_bins[right_idx + 1])
        
        return {
            "poc": round(float(poc), 4),
            "val": round(val, 4),
            "vah": round(vah, 4),
            "total_volume": float(total_volume)
        }
