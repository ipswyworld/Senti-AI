"""
Merges the hand-verified pilot metas (meta_registry.py) with every formula
auto-tagged from the "Tax" and "Loan" categories of the live formula
registry (formula_registry.py). This is the single source of truth for
"which formulas does the planner currently know about" — it re-derives the
Tax/Loan tags from the registry at import time rather than hand-copying
them, so it never drifts out of sync if formula_registry.py changes.
"""

import sys
from pathlib import Path
from typing import Dict

sys.path.insert(0, str(Path(__file__).resolve().parents[4]))  # repo root, for formula_registry.py
from formula_registry import CombinedFormulaRegistry  # noqa: E402

from .meta_registry import build_pilot_metas
from .auto_tag import auto_tag_category
from .types import FormulaMeta


def build_full_metas() -> Dict[str, FormulaMeta]:
    registry = CombinedFormulaRegistry()
    metas = build_pilot_metas()
    metas.update(auto_tag_category(registry, "Tax"))
    metas.update(auto_tag_category(registry, "Loan"))
    return metas
