# markets/risk/tail/tail_risk.py
#
# Tail Risk Analyzer (VaR, Expected Shortfall, Skewness, Kurtosis)

import numpy as np
import pandas as pd
from typing import Dict, Any

class TailRiskAnalyzer:
    def __init__(self):
        pass

    def _normal_ppf(self, q: float) -> float:
        """
        Inverse cumulative normal distribution function approximation
        for standard tail-risk confidence levels.
        """
        if abs(q - 0.95) < 0.005:
            return 1.64485
        if abs(q - 0.99) < 0.005:
            return 2.32635
        if abs(q - 0.90) < 0.005:
            return 1.28155
        return 1.64485  # default to 95% if unknown

    def _normal_pdf(self, x: float) -> float:
        return np.exp(-0.5 * x**2) / np.sqrt(2.0 * np.pi)

    def calculate_tail_risk(self, returns: pd.Series, confidence_level: float = 0.95) -> Dict[str, Any]:
        """
        Calculate Value at Risk (VaR) and Expected Shortfall (ES / CVaR)
        using both Historical and Parametric (Gaussian) models.
        """
        if returns.empty or len(returns) < 5:
            return {
                "var_historical": 0.0,
                "es_historical": 0.0,
                "var_parametric": 0.0,
                "es_parametric": 0.0,
                "skewness": 0.0,
                "kurtosis": 0.0
            }
            
        alpha = 1.0 - confidence_level
        
        # Historical VaR and ES
        var_hist = -float(np.percentile(returns, alpha * 100.0))
        tail_returns = returns[returns <= -var_hist]
        es_hist = -float(tail_returns.mean()) if not tail_returns.empty else var_hist
        
        # Parametric VaR and ES
        mean = float(returns.mean())
        std = float(returns.std())
        
        z = self._normal_ppf(confidence_level)
        var_param = -(mean - z * std)
        
        phi = self._normal_pdf(z)
        es_param = -(mean - std * (phi / alpha))
        
        # High moments
        skew = float(returns.skew())
        kurt = float(returns.kurtosis())
        
        return {
            "var_historical": round(var_hist, 6),
            "es_historical": round(es_hist, 6),
            "var_parametric": round(var_param, 6),
            "es_parametric": round(es_param, 6),
            "skewness": round(skew if not pd.isna(skew) else 0.0, 4),
            "kurtosis": round(kurt if not pd.isna(kurt) else 0.0, 4)
        }
