# shared/python_lib/tool_names.py
#
# Track 3 Wave 3.5: reads shared/schemas/tool_names.json (manually synced
# from core/src/tools/registry.rs's TOOL_REGISTRY) so Python-side tool
# definitions (e.g. models/senti_ml/tools/senti_markets_tools.py) can
# check their own tool names against the same canonical list Rust's
# ToolExecutor actually dispatches against, instead of silently drifting.

import json
import os
import logging
from functools import lru_cache

logger = logging.getLogger("shared.tool_names")

_SCHEMA_PATH = os.path.join(os.path.dirname(__file__), "..", "schemas", "tool_names.json")


@lru_cache(maxsize=1)
def _load() -> dict:
    with open(_SCHEMA_PATH, "r", encoding="utf-8") as f:
        return json.load(f)


def canonical_tool_names() -> set[str]:
    return set(_load()["tool_names"])


def check_python_tool_names(python_tool_names: list[str]) -> None:
    """
    Logs (does not raise — a hard failure here would take down a whole
    Python worker over a documentation-sync gap, not a real runtime
    error) any Python-defined tool name that isn't in Rust's canonical
    registry. Call this once at module import time from any Python file
    that defines a tool list, e.g.:

        check_python_tool_names([t["name"] for t in MARKETS_TOOLS])
    """
    unknown = set(python_tool_names) - canonical_tool_names()
    if unknown:
        logger.warning(
            "%d Python-defined tool name(s) are not in core::tools::registry's "
            "canonical list (shared/schemas/tool_names.json): %s — either the Rust "
            "registry needs these added, or this Python list has names Rust never "
            "dispatches to.",
            len(unknown), sorted(unknown),
        )
