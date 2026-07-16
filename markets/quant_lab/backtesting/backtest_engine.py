# markets/quant_lab/backtesting/backtest_engine.py
#
# Vectorized Backtester Engine (transaction costs, Sharpe ratio, drawdown)

import numpy as np
import pandas as pd
from typing import Dict, Any

class VectorizedBacktester:
    def __init__(self, initial_capital: float = 100000.0, transaction_cost: float = 0.001):
        self.initial_capital = initial_capital
        self.transaction_cost = transaction_cost

    def run_backtest(self, df: pd.DataFrame, signal_series: pd.Series) -> Dict[str, Any]:
        """
        Execute a vectorized backtest on a price series with a signal series.
        Signals: -1 (short), 0 (flat), 1 (long).
        """
        if df.empty or len(df) < 2 or len(signal_series) != len(df):
            return {
                "total_return_pct": 0.0,
                "sharpe_ratio": 0.0,
                "max_drawdown_pct": 0.0,
                "final_value": self.initial_capital,
                "transaction_costs_paid": 0.0
            }
            
        close = df["close"].astype(float)
        # Shift positions so they are entered on the next bar's open/close return
        positions = signal_series.shift(1).fillna(0.0)
        
        returns = close.pct_change().fillna(0.0)
        strategy_returns = positions * returns
        
        # Transaction costs
        position_changes = positions.diff().abs().fillna(0.0)
        costs = position_changes * self.transaction_cost
        net_returns = strategy_returns - costs
        
        equity_curve = (1.0 + net_returns).cumprod() * self.initial_capital
        
        total_return = (equity_curve.iloc[-1] / self.initial_capital) - 1.0
        
        std = net_returns.std()
        sharpe = (net_returns.mean() / std * np.sqrt(252.0)) if std > 0.0 else 0.0
        
        peaks = equity_curve.cummax()
        drawdowns = (equity_curve - peaks) / peaks
        max_dd = float(drawdowns.min())
        
        return {
            "total_return_pct": round(total_return * 100.0, 2),
            "sharpe_ratio": round(float(sharpe), 3),
            "max_drawdown_pct": round(max_dd * 100.0, 2),
            "final_value": round(float(equity_curve.iloc[-1]), 2),
            "transaction_costs_paid": round(float((costs * self.initial_capital).sum()), 2)
        }
