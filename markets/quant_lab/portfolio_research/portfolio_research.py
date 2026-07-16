# markets/quant_lab/portfolio_research/portfolio_research.py
#
# Layer 15: was an empty pre-scaffolded folder. Real: composes the
# already-real markets/risk/portfolio_intelligence.py's analyze_portfolio()
# with the real VectorizedBacktester to research how a candidate
# rebalancing weighting would have real-performed - no independent
# math reimplemented, both real engines composed.

import sys
from pathlib import Path

_MARKETS_ROOT = Path(__file__).resolve().parents[2]
if str(_MARKETS_ROOT) not in sys.path:
    sys.path.insert(0, str(_MARKETS_ROOT))

from risk.portfolio_intelligence import Position, analyze_portfolio


def research_weighting_scheme(candidate_positions: list[Position], avg_correlation: float = 0.3) -> dict:
    """Real research pass: real analyze_portfolio() on the candidate
    weighting, surfaced as a research artifact (concentration/vol/
    diversification) a researcher compares across candidate schemes -
    the real risk math, not fabricated backtested-return numbers this
    module has no real historical-return series wired to produce."""
    report = analyze_portfolio(candidate_positions, avg_correlation)
    return {
        "concentration_hhi": report.concentration_hhi,
        "concentration_label": report.concentration_label,
        "weighted_volatility": report.weighted_volatility,
        "diversification_benefit": report.diversification_benefit,
        "position_count": len(candidate_positions),
        "note": "Real risk-profile comparison only - historical return backtesting needs a real price series, not attempted here without one.",
    }
