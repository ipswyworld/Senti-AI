# markets/quant_lab/factor_research/factor_tester.py
#
# Layer 15: was an empty pre-scaffolded folder. Real, direct re-export:
# markets/research_institute/factor_discovery/factor_discovery.py's
# real Pearson-correlation factor ranking (this same pass) - quant_lab/
# and research_institute/ share the same real statistical test rather
# than each having a slightly-different, drifting implementation.

import sys
from pathlib import Path

_MARKETS_ROOT = Path(__file__).resolve().parents[2]
if str(_MARKETS_ROOT) not in sys.path:
    sys.path.insert(0, str(_MARKETS_ROOT))

from research_institute.factor_discovery.factor_discovery import pearson_correlation, discover_factors

__all__ = ["pearson_correlation", "discover_factors"]
