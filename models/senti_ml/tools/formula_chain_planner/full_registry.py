"""
Merges the hand-verified pilot metas (meta_registry.py) with every formula auto-tagged from the live formula
registry (formula_registry.py). This is the single source of truth for "which formulas does the planner currently
know about": it re-derives the tags from the registry at import time rather than hand-copying them, so it never
drifts out of sync if formula_registry.py changes.

R-2b (2026-12-23): every category is tagged, not only Tax and Loan. That is safe because of how auto_tag works:
concepts are formula-scoped ("<formula>.<param>"), so a formula from a newly tagged category is a reachable leaf
but can never be silently chained into another formula's input; confirmed-fake or buggy formulas stay hard-gated
(EXCLUDED_FORMULAS); and formulas from categories the line-by-line audit has not reached keep the lower flat
UNVERIFIED_CONFIDENCE, so an audited formula is always preferred when both could answer. Pass `categories` to
restrict the set (the old behaviour is build_full_metas(categories=("Tax", "Loan"))).
"""

import sys
from pathlib import Path
from typing import Dict, Iterable, Optional

sys.path.insert(0, str(Path(__file__).resolve().parents[4]))  # repo root, for formula_registry.py
from formula_registry import CombinedFormulaRegistry  # noqa: E402

from .meta_registry import build_pilot_metas
from .auto_tag import auto_tag_category
from .types import FormulaMeta

# Tagged first, so when two categories hold a formula of the same name the audited one wins.
AUDITED_FIRST = ("Tax", "Loan")


def build_full_metas(categories: Optional[Iterable[str]] = None) -> Dict[str, FormulaMeta]:
    registry = CombinedFormulaRegistry()
    metas = build_pilot_metas()
    wanted = list(categories) if categories is not None else list(registry.categories.keys())
    ordered = [c for c in AUDITED_FIRST if c in wanted] + sorted(c for c in wanted if c not in AUDITED_FIRST)
    for category in ordered:
        for name, meta in auto_tag_category(registry, category).items():
            # Never let a later (unaudited) category replace a pilot or an audited formula of the same name.
            metas.setdefault(name, meta)
    return metas
