"""
Merges the hand-verified pilot metas (meta_registry.py) with formulas auto-tagged from the live formula registry
(formula_registry.py). This is the single source of truth for "which formulas does the planner currently know
about": it re-derives the tags from the registry at import time rather than hand-copying them, so it never drifts
out of sync if formula_registry.py changes.

R-2b (2026-12-23): any category can now be tagged (`build_full_metas(categories=...)`, or every category with
`tag_all_categories()`). Tagging is safe for any category: concepts are formula-scoped ("<formula>.<param>"), so a
newly tagged formula cannot be silently chained into another formula's input; confirmed-fake or buggy formulas stay
hard-gated (EXCLUDED_FORMULAS); unaudited categories keep the lower flat UNVERIFIED_CONFIDENCE; and audited
categories are tagged first, so a same-named formula from a later category never displaces one.

What a category still needs before it goes LIVE (into PLANNED_CATEGORIES, the default the decision engine uses):
its concepts written into reasoning_engine/data/concepts.json (R-9), with a gloss, synonyms and cue words, because
the language layer maps a user's words to concepts through that file. Auto-generating those would add matching
noise, so each category is added here once its concepts are authored; test_concept_registry enforces it.
"""

import sys
from pathlib import Path
from typing import Dict, Iterable, Optional

sys.path.insert(0, str(Path(__file__).resolve().parents[4]))  # repo root, for formula_registry.py
from formula_registry import CombinedFormulaRegistry  # noqa: E402

from .meta_registry import build_pilot_metas
from .auto_tag import auto_tag_category
from .types import FormulaMeta

# Categories the planner uses by default: audited AND with their concepts authored in concepts.json.
PLANNED_CATEGORIES = ("Tax", "Loan")
# Tagged first, so when two categories hold a formula of the same name the audited one wins.
AUDITED_FIRST = ("Tax", "Loan")


def build_full_metas(categories: Optional[Iterable[str]] = PLANNED_CATEGORIES) -> Dict[str, FormulaMeta]:
    """Pilot metas plus the formulas of `categories` (default PLANNED_CATEGORIES; None = every category)."""
    registry = CombinedFormulaRegistry()
    metas = build_pilot_metas()
    wanted = list(registry.categories.keys()) if categories is None else list(categories)
    ordered = [c for c in AUDITED_FIRST if c in wanted] + sorted(c for c in wanted if c not in AUDITED_FIRST)
    for category in ordered:
        for name, meta in auto_tag_category(registry, category).items():
            # Never let a later (unaudited) category replace a pilot or an audited formula of the same name.
            metas.setdefault(name, meta)
    return metas


def tag_all_categories() -> Dict[str, FormulaMeta]:
    """Every category tagged: for tools (tag_report.py) and for drafting the next category's concepts."""
    return build_full_metas(categories=None)
