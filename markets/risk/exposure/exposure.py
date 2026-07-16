# markets/risk/exposure/exposure.py
#
# Exposure Tracker (Gross/net exposures, beta-adjusted exposures, concentration)

import numpy as np
import pandas as pd
from typing import Dict, Any, List

class ExposureTracker:
    def __init__(self):
        pass

    def calculate_exposures(self, positions: List[Dict[str, Any]], market_betas: Dict[str, float]) -> Dict[str, Any]:
        """
        Calculate gross, net, and beta-adjusted exposure, plus concentrations.
        Positions is a list of dicts with: 'symbol', 'market_value', 'side' ('long' or 'short'), 'sector', 'country'.
        """
        if not positions:
            return {
                "long_value": 0.0,
                "short_value": 0.0,
                "gross_exposure": 0.0,
                "net_exposure": 0.0,
                "beta_adjusted_exposure": 0.0,
                "net_exposure_pct": 0.0,
                "sector_concentrations": {},
                "country_concentrations": {}
            }
            
        long_val = 0.0
        short_val = 0.0
        beta_adj_val = 0.0
        
        sector_concentrations = {}
        country_concentrations = {}
        
        for pos in positions:
            mv = float(pos.get("market_value", 0.0))
            side = str(pos.get("side", "long")).lower()
            symbol = str(pos.get("symbol", ""))
            sector = str(pos.get("sector", "unknown"))
            country = str(pos.get("country", "unknown"))
            
            beta = float(market_betas.get(symbol, 1.0))
            
            if side == "long":
                long_val += mv
                beta_adj_val += mv * beta
            else:
                short_val += mv
                beta_adj_val -= mv * beta
                
            sector_concentrations[sector] = sector_concentrations.get(sector, 0.0) + mv
            country_concentrations[country] = country_concentrations.get(country, 0.0) + mv
            
        gross_exp = long_val + short_val
        net_exp = long_val - short_val
        
        if gross_exp > 0:
            sector_concentrations = {k: round(v / gross_exp, 4) for k, v in sector_concentrations.items()}
            country_concentrations = {k: round(v / gross_exp, 4) for k, v in country_concentrations.items()}
            
        return {
            "long_value": round(long_val, 2),
            "short_value": round(short_val, 2),
            "gross_exposure": round(gross_exp, 2),
            "net_exposure": round(net_exp, 2),
            "beta_adjusted_exposure": round(beta_adj_val, 2),
            "net_exposure_pct": round(net_exp / gross_exp * 100.0, 2) if gross_exp > 0 else 0.0,
            "sector_concentrations": sector_concentrations,
            "country_concentrations": country_concentrations
        }
