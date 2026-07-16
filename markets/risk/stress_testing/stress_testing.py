# markets/risk/stress_testing/stress_testing.py
#
# Stress Tester (Historical scenario shocks, macro risk simulations)

import numpy as np
import pandas as pd
from typing import Dict, Any, List

class StressTester:
    def __init__(self):
        # Scenario shocks for different asset classes
        self.scenarios = {
            "gfc_2008": {
                "equity": -0.40,
                "forex": 0.12,
                "crypto": -0.70,
                "commodity": -0.30
            },
            "covid_2020": {
                "equity": -0.30,
                "forex": 0.05,
                "crypto": -0.50,
                "commodity": -0.15
            },
            "rate_spike_150bps": {
                "equity": -0.10,
                "forex": -0.03,
                "crypto": -0.20,
                "commodity": 0.05
            },
            "currency_devaluation_20pct": {
                "equity": 0.05,
                "forex": -0.20,
                "crypto": 0.10,
                "commodity": 0.15
            }
        }

    def run_stress_test(self, positions: List[Dict[str, Any]]) -> Dict[str, Any]:
        """
        Run stress test scenarios on the portfolio.
        positions: list of dicts with: 'symbol', 'market_value', 'asset_class' ('equity', 'forex', 'crypto', 'commodity'), 'side'.
        """
        if not positions:
            return {}
            
        total_value = sum(float(p.get("market_value", 0.0)) for p in positions)
        results = {}
        
        for name, shocks in self.scenarios.items():
            portfolio_loss = 0.0
            for pos in positions:
                mv = float(pos.get("market_value", 0.0))
                asset_class = str(pos.get("asset_class", "equity")).lower()
                side = str(pos.get("side", "long")).lower()
                
                # Resolve asset class shock
                shock = shocks.get(asset_class, shocks.get("equity", -0.10))
                
                # Apply shock based on position side
                if side == "long":
                    change = mv * shock
                else:
                    change = -mv * shock
                    
                portfolio_loss += change
                
            results[name] = {
                "dollar_change": round(portfolio_loss, 2),
                "percentage_change": round((portfolio_loss / total_value * 100.0) if total_value > 0.0 else 0.0, 2)
            }
            
        return results
