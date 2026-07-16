# markets/intelligence/portfolio_builder/portfolio_pipeline.py
#
# Multi-Asset Client Portfolio Builder Pipeline
# Allocates capital across asset classes, enforces investment constraints/exclusions,
# analyzes concentration and risk metrics, and stress-tests portfolios under historic shocks.

import sys
import logging
from datetime import datetime, timezone
from pathlib import Path
from typing import Dict, Any, List, Optional

# Resolve paths
_ROOT = Path(__file__).resolve().parents[3]
for p in (_ROOT, _ROOT / "markets", _ROOT / "models" / "senti_ml", _ROOT / "markets" / "risk"):
    if str(p) not in sys.path:
        sys.path.insert(0, str(p))

try:
    from portfolio_intelligence import analyze_portfolio, Position
    from stress_testing import StressTester
except ImportError:
    try:
        from markets.risk.portfolio_intelligence import analyze_portfolio, Position
        from markets.risk.stress_testing.stress_testing import StressTester
    except ImportError:
        # Emergency definitions in case of environment differences
        from dataclasses import dataclass
        @dataclass
        class Position:
            symbol: str
            weight: float
            volatility: float
        def analyze_portfolio(positions, avg_corr=0.3):
            return None
        class StressTester:
            def run_stress_test(self, pos): return {}

logger = logging.getLogger("markets.intelligence.portfolio")


class PortfolioPipeline:
    """
    Multi-Asset Client Portfolio Builder.
    Constructs custom portfolios, applies exclusions/constraints, and evaluates
    risk parameters (HHI concentration, correlation-adjusted volatility, macro shocks).
    """

    def __init__(self):
        self.stress_tester = StressTester()

    def get_base_allocations(self, risk_profile: str) -> Dict[str, float]:
        """
        Retrieves base target asset class allocations based on risk profile.
        """
        rp = risk_profile.lower()
        if rp == "conservative":
            return {
                "equities": 0.20,
                "fixed_income": 0.60,
                "crypto": 0.00,
                "commodities": 0.10,
                "cash": 0.10
            }
        elif rp == "aggressive":
            return {
                "equities": 0.75,
                "fixed_income": 0.10,
                "crypto": 0.08,
                "commodities": 0.04,
                "cash": 0.03
            }
        else: # moderate
            return {
                "equities": 0.50,
                "fixed_income": 0.30,
                "crypto": 0.02,
                "commodities": 0.08,
                "cash": 0.10
            }

    def select_assets(self, exclusions: List[str] = None) -> Dict[str, List[Dict[str, Any]]]:
        """
        Returns the pool of assets available for selection per asset class, with volatilities.
        """
        excl = [e.lower() for e in (exclusions or [])]
        
        assets_pool = {
            "equities": [
                {"symbol": "AAPL", "name": "Apple Inc.", "volatility": 0.22, "region": "US"},
                {"symbol": "MSFT", "name": "Microsoft Corp.", "volatility": 0.20, "region": "US"},
                {"symbol": "TSLA", "name": "Tesla Inc.", "volatility": 0.45, "region": "US"},
                {"symbol": "SAFCOM", "name": "Safaricom PLC", "volatility": 0.26, "region": "KE"},
                {"symbol": "EQTY", "name": "Equity Group Holdings", "volatility": 0.28, "region": "KE"},
                {"symbol": "KCB", "name": "KCB Group PLC", "volatility": 0.30, "region": "KE"}
            ],
            "fixed_income": [
                {"symbol": "UST10Y", "name": "US 10-Year Treasury", "volatility": 0.08, "region": "US"},
                {"symbol": "KE_BOND", "name": "Kenya Treasury Bond", "volatility": 0.12, "region": "KE"}
            ],
            "crypto": [
                {"symbol": "BTC", "name": "Bitcoin", "volatility": 0.55, "region": "GLOBAL"},
                {"symbol": "ETH", "name": "Ethereum", "volatility": 0.65, "region": "GLOBAL"}
            ],
            "commodities": [
                {"symbol": "GLD", "name": "SPDR Gold Shares", "volatility": 0.15, "region": "GLOBAL"},
                {"symbol": "USO", "name": "United States Oil Fund", "volatility": 0.35, "region": "GLOBAL"}
            ],
            "cash": [
                {"symbol": "USD_CASH", "name": "US Dollar Cash", "volatility": 0.00, "region": "GLOBAL"},
                {"symbol": "KES_CASH", "name": "Kenya Shilling Cash", "volatility": 0.02, "region": "GLOBAL"}
            ]
        }
        
        # Apply exclusions
        filtered = {}
        for asset_class, assets in assets_pool.items():
            if asset_class in excl:
                filtered[asset_class] = []
                continue
            
            # Sub-filters (like 'fossil_fuels' excluding oil 'USO')
            sub_filtered = []
            for asset in assets:
                sym_lower = asset["symbol"].lower()
                if "fossil_fuels" in excl and sym_lower == "uso":
                    continue
                if "sin_stocks" in excl and sym_lower in ["alcohol", "gambling"]: # placeholder safety
                    continue
                sub_filtered.append(asset)
            filtered[asset_class] = sub_filtered
            
        return filtered

    def build_client_portfolio(
        self,
        client_id: str,
        risk_profile: str,
        investment_goals: List[str],
        capital: float,
        exclusions: List[str] = None
    ) -> Dict[str, Any]:
        """
        Generates allocation weights, populates assets, executes risk diagnostics,
        and applies historical stress test shocks.
        """
        logger.info(f"Building portfolio for client {client_id} (Risk: {risk_profile}, Capital: {capital})...")
        
        base_allocs = self.get_base_allocations(risk_profile)
        available_assets = self.select_assets(exclusions)
        
        # Adjust allocations based on exclusions
        adjusted_allocs = {}
        excluded_sum = 0.0
        active_classes = []
        
        for ac, weight in base_allocs.items():
            if not available_assets.get(ac):
                # Class excluded
                adjusted_allocs[ac] = 0.0
                excluded_sum += weight
            else:
                adjusted_allocs[ac] = weight
                active_classes.append(ac)
                
        # Redistribute excluded weight proportionally among remaining active classes
        if excluded_sum > 0.0 and active_classes:
            remaining_sum = sum(adjusted_allocs[c] for c in active_classes)
            if remaining_sum > 0.0:
                for c in active_classes:
                    adjusted_allocs[c] += (adjusted_allocs[c] / remaining_sum) * excluded_sum

        # Distribute capital within each asset class to individual assets
        portfolio_positions = []
        stress_test_positions = []
        
        for ac, class_weight in adjusted_allocs.items():
            if class_weight <= 0.0:
                continue
                
            assets = available_assets.get(ac, [])
            if not assets:
                continue
                
            # Equal weight allocation within the asset class for simplicity
            asset_weight_in_class = 1.0 / len(assets)
            for asset in assets:
                overall_weight = class_weight * asset_weight_in_class
                asset_capital = capital * overall_weight
                
                portfolio_positions.append({
                    "symbol": asset["symbol"],
                    "name": asset["name"],
                    "asset_class": ac,
                    "weight": round(overall_weight, 4),
                    "capital_allocated": round(asset_capital, 2),
                    "volatility": asset["volatility"],
                    "region": asset["region"]
                })
                
                # Format for risk stress tester
                stress_test_positions.append({
                    "symbol": asset["symbol"],
                    "market_value": asset_capital,
                    "asset_class": "equity" if ac == "equities" else ("crypto" if ac == "crypto" else ("commodity" if ac == "commodities" else "forex")),
                    "side": "long"
                })

        # Calculate risk reports (HHI, weighted correlation-adjusted vol)
        risk_report = None
        hhi_value = 0.0
        hhi_label = "unknown"
        portfolio_vol = 0.0
        diversification_benefit = 0.0
        largest_pos = None
        largest_weight = 0.0
        
        if portfolio_positions:
            pi_positions = [
                Position(symbol=p["symbol"], weight=p["weight"], volatility=p["volatility"])
                for p in portfolio_positions
            ]
            risk_report = analyze_portfolio(pi_positions, avg_correlation=0.35)
            
            if risk_report:
                hhi_value = risk_report.concentration_hhi
                hhi_label = risk_report.concentration_label
                portfolio_vol = risk_report.weighted_volatility
                diversification_benefit = risk_report.diversification_benefit
                largest_pos = risk_report.largest_position
                largest_weight = risk_report.largest_position_weight

        # Execute Stress Test
        stress_results = {}
        if stress_test_positions:
            stress_results = self.stress_tester.run_stress_test(stress_test_positions)

        # Build final response object
        return {
            "client_id": client_id,
            "risk_profile": risk_profile,
            "investment_goals": investment_goals,
            "capital": capital,
            "exclusions_applied": exclusions or [],
            "allocations": {k: round(v, 4) for k, v in adjusted_allocs.items()},
            "positions": portfolio_positions,
            "risk_analysis": {
                "concentration_hhi": hhi_value,
                "concentration_label": hhi_label,
                "expected_annual_volatility": portfolio_vol,
                "diversification_benefit": diversification_benefit,
                "largest_position": largest_pos,
                "largest_position_weight": largest_weight
            },
            "stress_test_scenarios": stress_results,
            "generated_at": datetime.now(timezone.utc).isoformat()
        }
