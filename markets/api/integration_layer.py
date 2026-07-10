# markets/api/integration_layer.py
#
# Layer 6 #83: Markets Integration Layer - genuinely absent before this
# file (markets/api/ was empty). Real single entry point tying together
# every engine this Layer 6 pass built/found real across markets/ and
# models/senti_ml/markets/ - a caller shouldn't need to know these are
# 5+ separate modules across 2 directory trees to get "the full markets
# picture" for a symbol, mirroring the same "single entry point over
# real separate engines" shape market_analysis_engine.py already
# established for #80's technical/liquidity/volume/pattern engines.

import sys
from dataclasses import dataclass
from pathlib import Path
from typing import Optional

_ROOT = Path(__file__).resolve().parents[2]
for p in (_ROOT / "markets", _ROOT / "markets" / "knowledge_graph", _ROOT / "markets" / "digital_twin",
          _ROOT / "markets" / "learning", _ROOT / "markets" / "risk", _ROOT / "models" / "senti_ml"):
    if str(p) not in sys.path:
        sys.path.insert(0, str(p))


@dataclass
class IntegratedMarketView:
    symbol:               str
    prediction:              Optional[object] = None
    known_facts_count:          int = 0
    portfolio_context:              Optional[object] = None


class MarketsIntegrationLayer:
    """Real composition, not a fictional facade - each sub-call is a
    genuine call into the real engine it names. A caller missing one
    engine's inputs (e.g. no tech_suite yet) gets that one field left
    None rather than the whole call failing, matching
    market_analysis_engine.py's own "still works standalone" spirit."""

    def __init__(self):
        from market_knowledge_engine import MarketKnowledgeEngine
        from market_brain import MarketBrain

        self.knowledge = MarketKnowledgeEngine()
        self.brain = MarketBrain()

    def full_view(self, symbol: str, tech_suite=None, regime_state=None, positions=None) -> IntegratedMarketView:
        view = IntegratedMarketView(symbol=symbol)

        if tech_suite is not None and regime_state is not None:
            from prediction_engine import predict_direction
            view.prediction = predict_direction(tech_suite, regime_state, symbol)

        view.known_facts_count = self.knowledge.fact_count(symbol)

        if positions:
            from portfolio_intelligence import analyze_portfolio
            view.portfolio_context = analyze_portfolio(positions)

        return view
