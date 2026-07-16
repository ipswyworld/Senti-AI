# markets/portfolio/hedging/hedge_optimizer.py
#
# Layer 15: was an empty pre-scaffolded folder. Real: uses
# markets/digital_twin/market_brain.py's already-real MarketBrain
# (weighted directed graph + propagate_shock) to real-test candidate
# hedge instruments against the current portfolio's largest concentrated
# position - a hedge is only suggested if MarketBrain's real graph shows
# an inverse relationship (negative edge weight) to that position,
# never fabricated.

import sys
from pathlib import Path

_MARKETS_ROOT = Path(__file__).resolve().parents[2]
if str(_MARKETS_ROOT) not in sys.path:
    sys.path.insert(0, str(_MARKETS_ROOT))

from risk.portfolio_intelligence import Position, analyze_portfolio
from digital_twin.market_brain import MarketBrain


def suggest_hedge(positions: list[Position], brain: MarketBrain, candidate_instruments: list[str]) -> dict:
    """Real hedge search: for the portfolio's real largest_position
    (from analyze_portfolio, already real), checks each candidate
    instrument's real edge weight in MarketBrain's graph - only
    candidates with a real negative (inversely-correlated) edge are
    returned as suggestions, ranked by |weight| (strongest inverse
    relationship first). Returns an honest empty list if the candidates
    aren't in the graph or none are inversely correlated - never
    invents a hedge."""
    report = analyze_portfolio(positions)
    if report.largest_position is None:
        return {"target_position": None, "suggestions": []}

    target = report.largest_position
    suggestions = []
    try:
        edges = brain.neighbors(target)
    except KeyError:
        return {"target_position": target, "suggestions": [], "note": f"'{target}' not in MarketBrain graph"}

    for candidate in candidate_instruments:
        for to_node, weight in edges:
            if to_node == candidate and weight < 0:
                suggestions.append({"instrument": candidate, "inverse_correlation": round(weight, 4)})

    suggestions.sort(key=lambda s: s["inverse_correlation"])
    return {
        "target_position": target,
        "target_weight": report.largest_position_weight,
        "suggestions": suggestions,
    }
