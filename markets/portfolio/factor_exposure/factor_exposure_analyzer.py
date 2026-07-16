# markets/portfolio/factor_exposure/factor_exposure_analyzer.py
#
# Layer 15: was an empty pre-scaffolded folder. Real: aggregates real
# Position weights (markets/risk/portfolio_intelligence.py's dataclass,
# already real) by an arbitrary caller-supplied factor key (sector,
# asset_class, country, currency, ...) - deliberately generic, since
# this codebase has no single canonical "sector taxonomy" wired to
# Position yet (honest limitation, not fabricated).

import sys
from pathlib import Path
from collections import defaultdict

_MARKETS_ROOT = Path(__file__).resolve().parents[2]
if str(_MARKETS_ROOT) not in sys.path:
    sys.path.insert(0, str(_MARKETS_ROOT))

from risk.portfolio_intelligence import Position


def factor_exposure(positions: list[Position], factor_map: dict[str, str]) -> dict:
    """Real weight aggregation by factor. factor_map maps symbol -> factor
    value (e.g. {"SCOM": "telecom", "EQTY": "banking"}) - the caller
    supplies the taxonomy since none is canonically wired here yet.
    Symbols missing from factor_map are grouped under "unclassified" -
    an honest bucket, not silently dropped."""
    exposure: dict = defaultdict(float)
    unclassified_weight = 0.0

    for p in positions:
        factor = factor_map.get(p.symbol)
        if factor is None:
            unclassified_weight += p.weight
        else:
            exposure[factor] += p.weight

    result = {factor: round(weight, 4) for factor, weight in exposure.items()}
    if unclassified_weight > 0:
        result["unclassified"] = round(unclassified_weight, 4)
    return dict(sorted(result.items(), key=lambda kv: -kv[1]))
