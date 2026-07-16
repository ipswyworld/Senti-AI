# markets/technical/patterns/geometric_patterns.py
#
# Geometric chart pattern detection engine (Head & Shoulders, Triangles, Flags)

import numpy as np
import pandas as pd
from typing import List, Dict, Any, Tuple
from dataclasses import dataclass

@dataclass
class GeometricPattern:
    pattern_type: str
    confidence: float
    key_level: float
    start_idx: int
    end_idx: int
    description: str

class GeometricPatternDetector:
    def __init__(self, swing_window: int = 5):
        self.swing_window = swing_window

    def find_swings(self, series: pd.Series, kind: str) -> List[Tuple[int, float]]:
        swings = []
        n = len(series)
        for i in range(self.swing_window, n - self.swing_window):
            window_slice = series.iloc[i - self.swing_window : i + self.swing_window + 1]
            val = series.iloc[i]
            if kind == "high" and val == window_slice.max():
                swings.append((i, float(val)))
            elif kind == "low" and val == window_slice.min():
                swings.append((i, float(val)))
        return swings

    def detect_head_and_shoulders(self, highs: List[Tuple[int, float]], lows: List[Tuple[int, float]], prices: pd.Series) -> List[GeometricPattern]:
        patterns = []
        if len(highs) < 3:
            return patterns
        for i in range(len(highs) - 2):
            left, head, right = highs[i], highs[i+1], highs[i+2]
            if left[1] < head[1] and right[1] < head[1]:
                shoulder_diff = abs(left[1] - right[1]) / left[1]
                if shoulder_diff < 0.05:
                    trough1_slice = prices.iloc[left[0]:head[0]]
                    trough2_slice = prices.iloc[head[0]:right[0]]
                    if trough1_slice.empty or trough2_slice.empty:
                        continue
                    trough1_val = trough1_slice.min()
                    trough2_val = trough2_slice.min()
                    neckline_diff = abs(trough1_val - trough2_val) / trough1_val
                    if neckline_diff < 0.03:
                        confidence = 1.0 - (shoulder_diff * 5) - (neckline_diff * 10)
                        patterns.append(GeometricPattern(
                            pattern_type="head_and_shoulders",
                            confidence=round(max(0.4, min(confidence, 1.0)), 2),
                            key_level=round((trough1_val + trough2_val) / 2, 4),
                            start_idx=left[0],
                            end_idx=right[0],
                            description=f"Head & Shoulders: Left Shoulder at {left[1]}, Head at {head[1]}, Right Shoulder at {right[1]}, Neckline near {round((trough1_val+trough2_val)/2, 2)}"
                        ))
        return patterns

    def detect_inverse_head_and_shoulders(self, lows: List[Tuple[int, float]], highs: List[Tuple[int, float]], prices: pd.Series) -> List[GeometricPattern]:
        patterns = []
        if len(lows) < 3:
            return patterns
        for i in range(len(lows) - 2):
            left, head, right = lows[i], lows[i+1], lows[i+2]
            if left[1] > head[1] and right[1] > head[1]:
                shoulder_diff = abs(left[1] - right[1]) / abs(left[1])
                if shoulder_diff < 0.05:
                    peak1_slice = prices.iloc[left[0]:head[0]]
                    peak2_slice = prices.iloc[head[0]:right[0]]
                    if peak1_slice.empty or peak2_slice.empty:
                        continue
                    peak1_val = peak1_slice.max()
                    peak2_val = peak2_slice.max()
                    neckline_diff = abs(peak1_val - peak2_val) / peak1_val
                    if neckline_diff < 0.03:
                        confidence = 1.0 - (shoulder_diff * 5) - (neckline_diff * 10)
                        patterns.append(GeometricPattern(
                            pattern_type="inverse_head_and_shoulders",
                            confidence=round(max(0.4, min(confidence, 1.0)), 2),
                            key_level=round((peak1_val + peak2_val) / 2, 4),
                            start_idx=left[0],
                            end_idx=right[0],
                            description=f"Inverse Head & Shoulders: Left Shoulder at {left[1]}, Head at {head[1]}, Right Shoulder at {right[1]}, Neckline near {round((peak1_val+peak2_val)/2, 2)}"
                        ))
        return patterns

    def detect_triangles(self, highs: List[Tuple[int, float]], lows: List[Tuple[int, float]]) -> List[GeometricPattern]:
        patterns = []
        if len(highs) < 2 or len(lows) < 2:
            return patterns
        
        all_swings = sorted([(h[0], h[1], "high") for h in highs] + [(l[0], l[1], "low") for l in lows])
        if len(all_swings) >= 4:
            recent = all_swings[-4:]
            r_highs = [x for x in recent if x[2] == "high"]
            r_lows = [x for x in recent if x[2] == "low"]
            if len(r_highs) == 2 and len(r_lows) == 2:
                h1, h2 = r_highs[0], r_highs[1]
                l1, l2 = r_lows[0], r_lows[1]
                
                high_slope = (h2[1] - h1[1]) / (h2[0] - h1[0])
                low_slope = (l2[1] - l1[1]) / (l2[0] - l1[0])
                
                if high_slope < -0.01 and low_slope > 0.01:
                    patterns.append(GeometricPattern(
                        pattern_type="symmetrical_triangle",
                        confidence=0.75,
                        key_level=round((h2[1] + l2[1]) / 2, 4),
                        start_idx=min(h1[0], l1[0]),
                        end_idx=max(h2[0], l2[0]),
                        description=f"Symmetrical Triangle: converging trendlines (upper slope {high_slope:.4f}, lower slope {low_slope:.4f})"
                    ))
                elif abs(high_slope) < 0.01 and low_slope > 0.01:
                    patterns.append(GeometricPattern(
                        pattern_type="ascending_triangle",
                        confidence=0.8,
                        key_level=round(h2[1], 4),
                        start_idx=min(h1[0], l1[0]),
                        end_idx=max(h2[0], l2[0]),
                        description=f"Ascending Triangle: flat resistance at {round(h2[1], 2)} and rising support"
                    ))
                elif high_slope < -0.01 and abs(low_slope) < 0.01:
                    patterns.append(GeometricPattern(
                        pattern_type="descending_triangle",
                        confidence=0.8,
                        key_level=round(l2[1], 4),
                        start_idx=min(h1[0], l1[0]),
                        end_idx=max(h2[0], l2[0]),
                        description=f"Descending Triangle: flat support at {round(l2[1], 2)} and falling resistance"
                    ))
        return patterns

    def detect_flags(self, df: pd.DataFrame) -> List[GeometricPattern]:
        patterns = []
        n = len(df)
        if n < 15:
            return patterns
        close = df["close"].astype(float)
        
        pole_len = 5
        flag_len = 5
        for i in range(pole_len + flag_len, n):
            pole_start = i - pole_len - flag_len
            pole_end = i - flag_len
            pole_return = (close.iloc[pole_end] - close.iloc[pole_start]) / close.iloc[pole_start]
            
            flag_start = pole_end
            flag_end = i
            flag_return = (close.iloc[flag_end] - close.iloc[flag_start]) / close.iloc[flag_start]
            
            if "volume" in df.columns:
                vol = df["volume"].astype(float)
                pole_vol = vol.iloc[pole_start:pole_end].mean()
                flag_vol = vol.iloc[flag_start:flag_end].mean()
                vol_ratio = pole_vol / max(flag_vol, 1.0)
            else:
                vol_ratio = 2.0
                
            if pole_return > 0.05 and flag_return < 0.0 and flag_return > -0.03 and vol_ratio > 1.2:
                patterns.append(GeometricPattern(
                    pattern_type="bull_flag",
                    confidence=0.7,
                    key_level=float(close.iloc[pole_end]),
                    start_idx=pole_start,
                    end_idx=flag_end,
                    description=f"Bull Flag: {pole_return*100:.1f}% pole surge followed by minor consolidation"
                ))
            elif pole_return < -0.05 and flag_return > 0.0 and flag_return < 0.03 and vol_ratio > 1.2:
                patterns.append(GeometricPattern(
                    pattern_type="bear_flag",
                    confidence=0.7,
                    key_level=float(close.iloc[pole_end]),
                    start_idx=pole_start,
                    end_idx=flag_end,
                    description=f"Bear Flag: {pole_return*100:.1f}% drop followed by minor correction channel"
                ))
        return patterns

    def analyze(self, df: pd.DataFrame) -> List[GeometricPattern]:
        if df is None or len(df) < self.swing_window * 3:
            return []
        high = df["high"].astype(float)
        low = df["low"].astype(float)
        close = df["close"].astype(float)
        
        high_swings = self.find_swings(high, "high")
        low_swings = self.find_swings(low, "low")
        
        patterns = []
        patterns.extend(self.detect_head_and_shoulders(high_swings, low_swings, close))
        patterns.extend(self.detect_inverse_head_and_shoulders(low_swings, high_swings, close))
        patterns.extend(self.detect_triangles(high_swings, low_swings))
        patterns.extend(self.detect_flags(df))
        return patterns
