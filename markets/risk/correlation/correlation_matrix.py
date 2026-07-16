# markets/risk/correlation/correlation_matrix.py
#
# Correlation Analyzer (Correlation matrices, rolling correlation, covariance)

import numpy as np
import pandas as pd
from typing import Dict, Any, List

class CorrelationAnalyzer:
    def __init__(self):
        pass

    def calculate_correlation_matrix(self, prices_df: pd.DataFrame) -> pd.DataFrame:
        """
        Calculate Pearson correlation matrix of asset returns.
        prices_df columns should be symbols, values should be prices.
        """
        if prices_df.empty or len(prices_df) < 2:
            return pd.DataFrame()
        returns = prices_df.pct_change().dropna()
        return returns.corr()

    def calculate_rolling_correlation(self, series_a: pd.Series, series_b: pd.Series, window: int = 20) -> pd.Series:
        """
        Calculate rolling Pearson correlation between two price series.
        """
        ret_a = series_a.pct_change()
        ret_b = series_b.pct_change()
        df = pd.concat([ret_a, ret_b], axis=1).dropna()
        if len(df) < window:
            return pd.Series(index=df.index, dtype=float)
        return df.iloc[:, 0].rolling(window).corr(df.iloc[:, 1])

    def calculate_covariance_matrix(self, prices_df: pd.DataFrame, annualize_factor: float = 252.0) -> pd.DataFrame:
        """
        Calculate covariance matrix of asset returns, annualized.
        """
        if prices_df.empty or len(prices_df) < 2:
            return pd.DataFrame()
        returns = prices_df.pct_change().dropna()
        return returns.cov() * annualize_factor
