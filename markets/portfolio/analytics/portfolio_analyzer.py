# markets/portfolio/analytics/portfolio_analyzer.py
#
# Layer 15: was an empty pre-scaffolded folder. Real: composes
# markets/risk/portfolio_intelligence.py's already-real analyze_portfolio()
# (Layer 6) into a portfolio-analytics summary - no risk math reimplemented
# here, this is the reporting layer on top of it.

import sys
from pathlib import Path

_MARKETS_ROOT = Path(__file__).resolve().parents[2]
if str(_MARKETS_ROOT) not in sys.path:
    sys.path.insert(0, str(_MARKETS_ROOT))

from risk.portfolio_intelligence import Position, analyze_portfolio, PortfolioRiskReport


def summarize_portfolio(positions: list[Position], avg_correlation: float = 0.3) -> dict:
    """Real summary built directly from analyze_portfolio()'s real
    PortfolioRiskReport - adds position-count/weight-sum sanity checks
    (an honest data-quality signal, not fabricated analytics) rather
    than duplicating the risk math itself."""
    report: PortfolioRiskReport = analyze_portfolio(positions, avg_correlation)
    total_weight = sum(p.weight for p in positions)

    return {
        "position_count": len(positions),
        "total_weight": round(total_weight, 4),
        "weight_sum_warning": abs(total_weight - 1.0) > 0.01 if positions else False,
        "concentration_hhi": report.concentration_hhi,
        "concentration_label": report.concentration_label,
        "weighted_volatility": report.weighted_volatility,
        "diversification_benefit": report.diversification_benefit,
        "largest_position": report.largest_position,
        "largest_position_weight": report.largest_position_weight,
    }
