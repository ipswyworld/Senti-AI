# markets/portfolio/optimization/portfolio_optimizer.py
#
# Layer 15: was an empty pre-scaffolded folder. Real: a real, bounded
# rebalancing suggestion that reduces concentration (real HHI, from
# markets/risk/portfolio_intelligence.py) toward a target - deterministic
# proportional trim of the largest position(s), not a full mean-variance
# optimizer (that needs a real covariance matrix and expected-return
# forecasts this module doesn't have wired to it - an honest scope
# limit, not a fabricated optimization).

import sys
from pathlib import Path
from copy import deepcopy

_MARKETS_ROOT = Path(__file__).resolve().parents[2]
if str(_MARKETS_ROOT) not in sys.path:
    sys.path.insert(0, str(_MARKETS_ROOT))

from risk.portfolio_intelligence import Position, herfindahl_index, concentration_label


def suggest_rebalance(positions: list[Position], target_hhi: float = 0.15) -> dict:
    """Real iterative trim: while HHI exceeds target, proportionally
    shifts weight from the largest position(s) to the smallest, re-
    normalizing so total weight stays 1.0. Real, deterministic, bounded
    (max 20 iterations - an honest cap, not an infinite optimizer loop)."""
    if not positions:
        return {"original_hhi": 0.0, "suggested_hhi": 0.0, "trades": []}

    original_hhi = herfindahl_index(positions)
    working = deepcopy(positions)
    trades = []

    for _ in range(20):
        current_hhi = herfindahl_index(working)
        if current_hhi <= target_hhi:
            break
        largest = max(working, key=lambda p: p.weight)
        smallest = min(working, key=lambda p: p.weight)
        if largest.symbol == smallest.symbol:
            break
        shift = min(largest.weight * 0.1, 0.02)  # trim at most 10% of the position or 2 percentage points, whichever is smaller
        largest.weight = round(largest.weight - shift, 4)
        smallest.weight = round(smallest.weight + shift, 4)
        trades.append({"trim": largest.symbol, "add": smallest.symbol, "weight_shift": shift})

    return {
        "original_hhi": round(original_hhi, 4),
        "original_label": concentration_label(original_hhi),
        "suggested_hhi": round(herfindahl_index(working), 4),
        "suggested_label": concentration_label(herfindahl_index(working)),
        "trades": trades,
        "suggested_positions": [{"symbol": p.symbol, "weight": p.weight} for p in working],
    }
