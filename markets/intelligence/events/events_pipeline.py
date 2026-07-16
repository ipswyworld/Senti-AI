# markets/intelligence/events/events_pipeline.py
#
# Corporate Earnings & Calendar Events Evaluator Pipeline
# Evaluates actual vs. expected corporate earnings surprises, economic calendar releases,
# and translates surprise margins/volatility metrics into market shockwaves.

import sys
import logging
from datetime import datetime, timezone, timedelta
from pathlib import Path
from typing import Dict, Any, List, Optional

# Resolve paths
_ROOT = Path(__file__).resolve().parents[3]
for p in (_ROOT, _ROOT / "markets", _ROOT / "models" / "senti_ml"):
    if str(p) not in sys.path:
        sys.path.insert(0, str(p))

from models.senti_ml.markets.sources.source_registry import SourceRegistry

logger = logging.getLogger("markets.intelligence.events")


class EventsPipeline:
    """
    Ingests and evaluates corporate earnings releases and macroeconomic calendar events,
    calculating earnings surprises and producing asset-specific shocks.
    """

    def __init__(self):
        self.source_registry = SourceRegistry()

    def _simulate_earnings(self, symbols: List[str] = None) -> List[Dict[str, Any]]:
        """
        Simulates realistic upcoming or recent earnings calendar events for 
        major assets if Finnhub/yfinance APIs are throttled or empty.
        """
        now = datetime.now(timezone.utc)
        if not symbols:
            symbols = ["AAPL", "MSFT", "TSLA", "SAFCOM", "EQTY", "KCB"]

        mock_database = [
            {"symbol": "AAPL", "eps_estimate": 1.50, "eps_actual": 1.62, "revenue_estimate": 90.0, "revenue_actual": 92.5, "period": "Q3 2026", "date": (now - timedelta(days=2)).strftime("%Y-%m-%d")},
            {"symbol": "MSFT", "eps_estimate": 2.82, "eps_actual": 2.95, "revenue_estimate": 62.0, "revenue_actual": 63.8, "period": "Q3 2026", "date": (now - timedelta(days=1)).strftime("%Y-%m-%d")},
            {"symbol": "TSLA", "eps_estimate": 0.72, "eps_actual": 0.60, "revenue_estimate": 24.5, "revenue_actual": 23.8, "period": "Q3 2026", "date": (now - timedelta(days=3)).strftime("%Y-%m-%d")},
            {"symbol": "SAFCOM", "eps_estimate": 0.45, "eps_actual": 0.48, "revenue_estimate": 180.0, "revenue_actual": 188.5, "period": "H1 2026", "date": (now - timedelta(days=4)).strftime("%Y-%m-%d")}, # Revenue in KES B
            {"symbol": "EQTY", "eps_estimate": 1.20, "eps_actual": 1.34, "revenue_estimate": 85.0, "revenue_actual": 89.2, "period": "H1 2026", "date": (now - timedelta(days=5)).strftime("%Y-%m-%d")},
            {"symbol": "KCB", "eps_estimate": 2.10, "eps_actual": 1.95, "revenue_estimate": 110.0, "revenue_actual": 108.1, "period": "H1 2026", "date": (now - timedelta(days=6)).strftime("%Y-%m-%d")}
        ]

        result = []
        for item in mock_database:
            if symbols and item["symbol"] not in symbols:
                continue
            result.append(item)
        return result

    def _simulate_economic_events(self) -> List[Dict[str, Any]]:
        """
        Simulates economic calendar events.
        """
        now = datetime.now(timezone.utc)
        return [
            {
                "event": "Fed Interest Rate Decision",
                "country": "US",
                "importance": "high",
                "forecast": "5.25%-5.50%",
                "actual": "5.25%-5.50%",
                "status": "completed",
                "date": (now - timedelta(days=1)).strftime("%Y-%m-%d"),
                "volatility_impact": "high"
            },
            {
                "event": "US CPI inflation (YoY)",
                "country": "US",
                "importance": "high",
                "forecast": "3.1%",
                "actual": "3.2%",
                "status": "completed",
                "date": (now - timedelta(days=2)).strftime("%Y-%m-%d"),
                "volatility_impact": "high"
            },
            {
                "event": "US Initial Jobless Claims",
                "country": "US",
                "importance": "medium",
                "forecast": "215K",
                "actual": "220K",
                "status": "completed",
                "date": (now - timedelta(days=3)).strftime("%Y-%m-%d"),
                "volatility_impact": "medium"
            },
            {
                "event": "CBK Monetary Policy Committee Meeting",
                "country": "KE",
                "importance": "high",
                "forecast": "13.00%",
                "actual": "13.00%",
                "status": "completed",
                "date": (now - timedelta(days=5)).strftime("%Y-%m-%d"),
                "volatility_impact": "high"
            }
        ]

    async def fetch_earnings(self, symbols: List[str] = None, days_ahead: int = 14) -> List[Dict[str, Any]]:
        """
        Fetches earnings from source registry, falls back to simulated database.
        """
        try:
            today = datetime.now(timezone.utc)
            from_dt = (today - timedelta(days=30)).strftime("%Y-%m-%d")
            to_dt = (today + timedelta(days=days_ahead)).strftime("%Y-%m-%d")
            
            # Finnhub fetch
            events = await self.source_registry.fetch_earnings_calendar(from_dt, to_dt)
            if events:
                # Map to our standard format
                mapped = []
                for ev in events:
                    mapped.append({
                        "symbol": ev.get("symbol", ""),
                        "eps_estimate": ev.get("epsEstimate"),
                        "eps_actual": ev.get("epsActual"),
                        "revenue_estimate": ev.get("revenueEstimate"),
                        "revenue_actual": ev.get("revenueActual"),
                        "period": ev.get("period"),
                        "date": ev.get("date")
                    })
                if symbols:
                    mapped = [m for m in mapped if m["symbol"] in symbols]
                if mapped:
                    return mapped

            logger.info("Earnings calendar empty or API limit reached. Using simulated corporate earnings.")
            return self._simulate_earnings(symbols)
        except Exception as e:
            logger.error(f"Error fetching earnings calendar: {e}. Falling back to simulation.")
            return self._simulate_earnings(symbols)

    async def fetch_economic_events(self) -> List[Dict[str, Any]]:
        """
        Fetches macro economic events from calendar source.
        """
        try:
            events = await self.source_registry.fetch_economic_calendar()
            if events:
                # Map to standard format
                mapped = []
                for ev in events:
                    mapped.append({
                        "event": ev.get("event", ""),
                        "country": ev.get("country", "US"),
                        "importance": ev.get("importance", "medium"),
                        "forecast": ev.get("forecast"),
                        "actual": ev.get("actual"),
                        "status": ev.get("status", "scheduled"),
                        "date": ev.get("date"),
                        "volatility_impact": "high" if ev.get("importance") == "high" else "medium"
                    })
                return mapped
            
            logger.info("Economic calendar empty. Using simulated macro calendar.")
            return self._simulate_economic_events()
        except Exception as e:
            logger.error(f"Error fetching economic calendar: {e}. Falling back to simulation.")
            return self._simulate_economic_events()

    def evaluate_earnings(self, raw_earnings: List[Dict[str, Any]]) -> List[Dict[str, Any]]:
        """
        Calculates surprise metrics and maps them to a categorized rating.
        """
        evaluated = []
        for ev in raw_earnings:
            actual_eps = ev.get("eps_actual")
            estimate_eps = ev.get("eps_estimate")
            actual_rev = ev.get("revenue_actual")
            estimate_rev = ev.get("revenue_estimate")
            symbol = ev.get("symbol", "").upper()

            # Surprise EPS
            eps_surprise = 0.0
            if actual_eps is not None and estimate_eps is not None:
                if estimate_eps != 0:
                    eps_surprise = ((actual_eps - estimate_eps) / abs(estimate_eps)) * 100.0
                else:
                    eps_surprise = (actual_eps - estimate_eps) * 100.0

            # Surprise Revenue
            rev_surprise = 0.0
            if actual_rev is not None and estimate_rev is not None:
                if estimate_rev != 0:
                    rev_surprise = ((actual_rev - estimate_rev) / abs(estimate_rev)) * 100.0
                else:
                    rev_surprise = (actual_rev - estimate_rev) * 100.0

            # Surprise evaluation category
            avg_surprise = (eps_surprise + rev_surprise) / 2.0 if (actual_eps is not None and actual_rev is not None) else eps_surprise
            
            if avg_surprise >= 10.0:
                classification = "massive_beat"
                shock_coefficient = 0.08
            elif avg_surprise >= 1.5:
                classification = "beat"
                shock_coefficient = 0.03
            elif avg_surprise <= -10.0:
                classification = "massive_miss"
                shock_coefficient = -0.08
            elif avg_surprise <= -1.5:
                classification = "miss"
                shock_coefficient = -0.03
            else:
                classification = "inline"
                shock_coefficient = 0.00

            evaluated.append({
                "symbol": symbol,
                "period": ev.get("period", ""),
                "date": ev.get("date", ""),
                "eps": {
                    "estimate": estimate_eps,
                    "actual": actual_eps,
                    "surprise_pct": round(eps_surprise, 2)
                },
                "revenue": {
                    "estimate": estimate_rev,
                    "actual": actual_rev,
                    "surprise_pct": round(rev_surprise, 2)
                },
                "surprise_rating": classification,
                "shock_coefficient": shock_coefficient
            })
        return evaluated

    def run_events_pipeline_sync(self, earnings: List[Dict[str, Any]], eco_events: List[Dict[str, Any]]) -> Dict[str, Any]:
        """
        Processes earnings and calendar events, calculating asset-level shocks.
        """
        evaluated_earnings = self.evaluate_earnings(earnings)
        
        # Calculate asset shocks (to feed into digital twin/MarketBrain)
        shocks = {}
        for ev in evaluated_earnings:
            shocks[ev["symbol"]] = ev["shock_coefficient"]

        # Parse economic calendar expected volatility
        macro_vol_score = 0.0
        high_importance_count = 0
        for ev in eco_events:
            if ev.get("importance") == "high":
                high_importance_count += 1
                
        # Estimate daily expected economic policy shock magnitude
        if high_importance_count >= 3:
            macro_vol_score = 0.75 # Very high calendar day
        elif high_importance_count >= 1:
            macro_vol_score = 0.40 # Medium calendar day
        else:
            macro_vol_score = 0.15 # Calm calendar day

        return {
            "earnings_evaluations": evaluated_earnings,
            "economic_events": eco_events,
            "generated_asset_shocks": shocks,
            "economic_calendar_volatility_score": macro_vol_score,
            "scheduled_event_count": len(evaluated_earnings) + len(eco_events)
        }

    async def run_events_pipeline(self, symbols: List[str] = None, days_ahead: int = 14) -> Dict[str, Any]:
        """
        Runs the full events intelligence pipeline asynchronously.
        """
        logger.info("Running corporate and economic events pipeline...")
        raw_earnings = await self.fetch_earnings(symbols=symbols, days_ahead=days_ahead)
        raw_eco = await self.fetch_economic_events()
        
        results = self.run_events_pipeline_sync(raw_earnings, raw_eco)
        results["last_updated"] = datetime.now(timezone.utc).isoformat()
        return results
