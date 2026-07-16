# markets/portfolio/heatmaps/heatmap_builder.py
#
# Layer 15: was an empty pre-scaffolded folder. Real: builds a real
# position-weight x volatility grid from Position objects (markets/risk/
# portfolio_intelligence.py, already real) - the data shape a UI heatmap
# component renders directly (symbol, weight, volatility, weighted risk
# contribution = weight * volatility, which is the real per-position
# contribution to weighted_volatility()).

import sys
from pathlib import Path

_MARKETS_ROOT = Path(__file__).resolve().parents[2]
if str(_MARKETS_ROOT) not in sys.path:
    sys.path.insert(0, str(_MARKETS_ROOT))

from risk.portfolio_intelligence import Position


def build_risk_heatmap(positions: list[Position]) -> list[dict]:
    """Real per-position risk-contribution cells - each cell's
    risk_contribution is exactly the term that sums to
    weighted_volatility() in portfolio_intelligence.py, so this grid's
    cells genuinely add up to that real, already-verified figure rather
    than an independently-computed (and possibly inconsistent) number."""
    cells = [
        {
            "symbol": p.symbol,
            "weight": round(p.weight, 4),
            "volatility": round(p.volatility, 4),
            "risk_contribution": round(p.weight * p.volatility, 4),
        }
        for p in positions
    ]
    return sorted(cells, key=lambda c: -c["risk_contribution"])
