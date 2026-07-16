# markets/intelligence/cross_asset/cross_asset_pipeline.py
#
# Cross-Asset Correlation and Relationship Propagation Pipeline
# Links macro cycle signals, news, corporate events, and equities into a unified
# recommendation. Uses the MarketBrain digital twin to propagate macro shocks.

import sys
import logging
from datetime import datetime, timezone
from pathlib import Path
from typing import Dict, Any, List, Optional

# Resolve paths
_ROOT = Path(__file__).resolve().parents[3]
for p in (_ROOT, _ROOT / "markets", _ROOT / "models" / "senti_ml", 
          _ROOT / "markets" / "digital_twin", _ROOT / "markets" / "intelligence"):
    if str(p) not in sys.path:
        sys.path.insert(0, str(p))

# AUDIT FIX: this used to fall back to a silent no-op stub class
# (add_node/add_relationship/reset_shocks all `pass`, propagate_shock
# returning `{origin: mag}` as if no propagation happened) whenever both
# import paths failed. That stub was already broken in a way that proves
# it was never really exercised or tested: MarketBrain is constructed
# below with `decay_per_hop=`/`max_hops=` kwargs (matching the real
# markets/digital_twin/market_brain.py::MarketBrain.__init__ signature),
# but the stub's `__init__(self)` took no arguments at all - so if this
# fallback had ever actually triggered, it would have crashed with a
# TypeError immediately, not silently degraded. A stub that would blow up
# the moment it's used is not a real safety net; it just hides the real
# failure (a broken sys.path / missing dependency) behind a confusing
# stack trace one line later. Real fix: let the ImportError surface
# directly with a clear, actionable message instead.
try:
    from market_brain import MarketBrain
except ImportError:
    try:
        from markets.digital_twin.market_brain import MarketBrain
    except ImportError as e:
        logging.getLogger("markets.intelligence.cross_asset").error(
            "CrossAssetPipeline cannot import the real MarketBrain from "
            "either 'market_brain' or 'markets.digital_twin.market_brain' "
            "- sys.path is missing the digital_twin module or it failed "
            "to import for a real reason (see chained exception below). "
            "Refusing to silently degrade to a fake pipeline that returns "
            "unpropagated shock magnitudes."
        )
        raise ImportError(
            "CrossAssetPipeline requires the real markets.digital_twin.market_brain.MarketBrain "
            "- no fallback is provided (see comment above this import block)."
        ) from e

from markets.intelligence.macro.macro_pipeline import MacroPipeline
from markets.intelligence.news.news_pipeline import NewsPipeline
from markets.intelligence.events.events_pipeline import EventsPipeline
from markets.intelligence.equities.equities_pipeline import EquitiesPipeline

logger = logging.getLogger("markets.intelligence.cross_asset")


class CrossAssetPipeline:
    """
    Cross-Asset Research Intelligence Pipeline.
    Integrates macro states, news sentiments, corporate events, and propagates 
    systemic shocks across the MarketBrain digital twin relationship graph.
    """

    def __init__(self):
        self.market_brain = MarketBrain(decay_per_hop=0.50, max_hops=4)
        self.macro_pipeline = MacroPipeline()
        self.news_pipeline = NewsPipeline()
        self.events_pipeline = EventsPipeline()
        self.equities_pipeline = EquitiesPipeline()
        
        # Build correlation graph structure upon initialization
        self.build_relationship_graph()

    def build_relationship_graph(self) -> None:
        """
        Initializes MarketBrain nodes (macro indicators, sectors, assets)
        and configures correlation weights.
        """
        try:
            # 1. Add Nodes
            # Macro Indicators
            self.market_brain.add_node("US_INFLATION", "macro_indicator")
            self.market_brain.add_node("US_RATES", "macro_indicator")
            # Commodities
            self.market_brain.add_node("GLOBAL_OIL", "commodity")
            self.market_brain.add_node("GLOBAL_GOLD", "commodity")
            # Sectors
            self.market_brain.add_node("US_TECH", "sector")
            self.market_brain.add_node("KE_BANKING", "sector")
            # Equities
            self.market_brain.add_node("AAPL", "equity")
            self.market_brain.add_node("MSFT", "equity")
            self.market_brain.add_node("TSLA", "equity")
            self.market_brain.add_node("SAFCOM", "equity")
            self.market_brain.add_node("EQTY", "equity")
            self.market_brain.add_node("KCB", "equity")

            # 2. Add Weighted Directed Correlation Edges
            # High inflation triggers rate hikes
            self.market_brain.add_relationship("US_INFLATION", "US_RATES", 0.8)
            # High rates put pressure on tech valuation models
            self.market_brain.add_relationship("US_RATES", "US_TECH", -0.4)
            self.market_brain.add_relationship("US_RATES", "AAPL", -0.3)
            self.market_brain.add_relationship("US_RATES", "MSFT", -0.2)
            self.market_brain.add_relationship("US_RATES", "TSLA", -0.5)
            # Rate hikes improve bank lending margins (positive/neutral correlation)
            self.market_brain.add_relationship("US_RATES", "KE_BANKING", 0.15)
            
            # High oil prices hurt tech/manufacturing, help commodities
            self.market_brain.add_relationship("GLOBAL_OIL", "TSLA", -0.2)
            self.market_brain.add_relationship("GLOBAL_OIL", "US_TECH", -0.15)
            
            # Gold serves as safe-haven during inflation
            self.market_brain.add_relationship("US_INFLATION", "GLOBAL_GOLD", 0.4)

            # Sector connections to specific assets
            self.market_brain.add_relationship("US_TECH", "AAPL", 0.85)
            self.market_brain.add_relationship("US_TECH", "MSFT", 0.90)
            self.market_brain.add_relationship("US_TECH", "TSLA", 0.70)
            self.market_brain.add_relationship("KE_BANKING", "EQTY", 0.90)
            self.market_brain.add_relationship("KE_BANKING", "KCB", 0.90)
            
            logger.info("MarketBrain digital twin correlation graph constructed successfully.")
        except Exception as e:
            logger.error(f"Error building relationship graph: {e}")

    async def run_shock_propagation(self, origin_node: str, shock_magnitude: float) -> Dict[str, float]:
        """
        Applies a shock to an origin node and propagates it through the graph.
        Returns the shock influence scores on all affected entities.
        """
        logger.info(f"Propagating shock from '{origin_node}' with magnitude {shock_magnitude}...")
        self.market_brain.reset_shocks()
        affected = self.market_brain.propagate_shock(origin_node, shock_magnitude)
        return affected

    async def get_unified_cross_asset_rating(self, symbol: str) -> Dict[str, Any]:
        """
        Integrates macro cycle signals, news sentiment, corporate earnings, and
        graph shockwaves to calculate a final unified cross-asset investment score.
        """
        sym = symbol.upper()
        
        # 1. Run Sub-Pipelines
        macro_report = await self.macro_pipeline.run_macro_pipeline(country="KE" if sym in ["SAFCOM", "EQTY", "KCB"] else "US")
        news_report = await self.news_pipeline.run_news_pipeline(query=sym, symbols=[sym], limit=10)
        events_report = await self.events_pipeline.run_events_pipeline(symbols=[sym], days_ahead=14)
        equity_report = await self.equities_pipeline.run_equities_pipeline(sym)

        # 2. Extract Sub-Scores
        # Fundamental rating score (0 - 100)
        fundamental_score = equity_report.get("investment_grade", {}).get("score", 50.0)

        # News sentiment score (-1 to +1, map to 0 - 100)
        news_sentiment_val = news_report.get("symbol_sentiment", {}).get(sym, {}).get("sentiment_score", 0.0)
        news_score = (news_sentiment_val + 1.0) * 50.0  # e.g. +0.2 sentiment -> 60/100

        # Event shock (determine if recent earnings surprises or macroeconomic calendars create shockwaves)
        recent_earnings = events_report.get("earnings_evaluations", [])
        asset_event_surprise = 0.0
        for ev in recent_earnings:
            if ev["symbol"] == sym:
                # surprise_coefficient spans -0.08 to +0.08, map to a score adjustment
                asset_event_surprise = ev["shock_coefficient"] * 100.0 # -8 to +8

        # 3. Graph Shock Propagation
        # If macro environment is Stagflation/Recession, propagate a negative shock.
        # If it's Goldilocks, propagate a positive shock.
        macro_cycle = macro_report.get("cycle_regime", "Expansion")
        
        graph_shock_impact = 0.0
        try:
            if "Recession" in macro_cycle or "Stagflation" in macro_cycle:
                # Shock inflation and rates upward
                shock_results = await self.run_shock_propagation("US_INFLATION", 0.5)
                # Influence on asset
                graph_shock_impact = shock_results.get(sym, 0.0) * 100.0 # e.g. -0.15 shock -> -15 points
            elif "Goldilocks" in macro_cycle:
                # positive expansion shock
                shock_results = await self.run_shock_propagation("US_TECH" if sym not in ["SAFCOM", "EQTY", "KCB"] else "KE_BANKING", 0.4)
                graph_shock_impact = shock_results.get(sym, 0.0) * 100.0
        except Exception as e:
            logger.error(f"Error running graph shock propagation for rating: {e}")

        # 4. Blend Multi-Factor Scores
        # Weights: 40% Fundamentals, 20% News Sentiment, 20% Macro Cycle, 20% Event/Graph shocks
        macro_alignment_score = 80.0 if "Goldilocks" in macro_cycle else (40.0 if "Recession" in macro_cycle else 60.0)
        
        event_graph_score = 50.0 + asset_event_surprise + graph_shock_impact
        event_graph_score = max(0.0, min(100.0, event_graph_score))

        final_weighted_score = (
            (fundamental_score * 0.40) +
            (news_score * 0.20) +
            (macro_alignment_score * 0.20) +
            (event_graph_score * 0.20)
        )

        final_score = max(1.0, min(99.0, final_weighted_score))

        # Classify final cross-asset rating
        if final_score >= 72.0:
            final_rating = "BUY"
            alignment_narrative = f"{sym} shows strong fundamental support combined with positive macro tailwinds and supportive news flow."
        elif final_score >= 46.0:
            final_rating = "HOLD"
            alignment_narrative = f"{sym} is currently fair-valued with offsetting factors (e.g., solid fundamentals but neutral macro cycle or high shock levels)."
        else:
            final_rating = "SELL"
            alignment_narrative = f"{sym} carries substantial systemic risks, with negative news sentiment or deteriorating macroeconomic conditions."

        return {
            "symbol": sym,
            "cross_asset_rating": final_rating,
            "cross_asset_score": round(final_score, 1),
            "alignment_narrative": alignment_narrative,
            "contributing_scores": {
                "fundamentals": round(fundamental_score, 1),
                "news_sentiment": round(news_score, 1),
                "macro_alignment": round(macro_alignment_score, 1),
                "event_and_graph_shocks": round(event_graph_score, 1)
            },
            "sub_pipeline_summaries": {
                "macro_regime": macro_cycle,
                "news_sentiment_label": news_report.get("symbol_sentiment", {}).get(sym, {}).get("sentiment_label", "neutral"),
                "corporate_surprise": equity_report.get("valuation", {}).get("valuation_status", "fairly_valued")
            },
            "generated_at": datetime.now(timezone.utc).isoformat()
        }
