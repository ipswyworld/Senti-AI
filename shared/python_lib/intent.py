# shared/python_lib/intent.py
#
# Track 3 Wave 3.5: reads shared/schemas/intent.json (manually synced from
# the authoritative `fee/src/types.rs` Intent enum) so Python code has
# something real to validate an intent name against instead of either
# hardcoding a second copy or not checking at all.

import json
import os
from functools import lru_cache

_SCHEMA_PATH = os.path.join(os.path.dirname(__file__), "..", "schemas", "intent.json")


@lru_cache(maxsize=1)
def _load() -> dict:
    with open(_SCHEMA_PATH, "r", encoding="utf-8") as f:
        return json.load(f)


def all_intents() -> list[dict]:
    """Every known intent, each as {"name", "requires_fee", "category"}."""
    return _load()["intents"]


def intent_names() -> set[str]:
    return {i["name"] for i in all_intents()}


def is_valid_intent(name: str) -> bool:
    return name in intent_names()


def requires_fee(name: str) -> bool:
    """Whether this intent is FEE-computed (Rust's fee/ engine handles
    it) rather than tool-executed. Raises KeyError for an unknown name
    rather than silently returning False, since that distinction matters
    for routing."""
    for i in all_intents():
        if i["name"] == name:
            return i["requires_fee"]
    raise KeyError(f"Unknown intent '{name}' — not present in {_SCHEMA_PATH}")
