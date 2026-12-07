"""
Statutory rule versions, shared with the Rust fee engine.

Reads the same files the Rust engine compiles in (fee/jurisdictions/<country>/rules_*.json), so both engines answer
from one source of truth. A pack is in force from `effective_from` to `valid_to` inclusive (`valid_to: null` = still
in force). select_pack(jurisdiction, as_of) returns the pack in force on that date or raises NoRuleError; it never
falls back to another year's rules.

Where the files are: $SENTI_RULES_DIR if set, else the nearest fee/jurisdictions above this file (a checkout),
else /app/fee/jurisdictions (the worker images copy it there).
"""
from __future__ import annotations

import json
import os
from datetime import date, datetime
from functools import lru_cache
from pathlib import Path
from typing import Optional


class NoRuleError(LookupError):
    """No rule version of this jurisdiction is in force on the date asked about."""

    code = "NO_RULE"

    def __init__(self, jurisdiction: str, as_of: date, earliest: Optional[date] = None, latest_end: Optional[date] = None):
        self.jurisdiction, self.as_of, self.earliest, self.latest_end = jurisdiction, as_of, earliest, latest_end
        msg = f"NO_RULE: no {jurisdiction} rule version is in force on {as_of.isoformat()}"
        if earliest and as_of < earliest:
            msg += f" (earliest version held starts {earliest.isoformat()})"
        elif latest_end:
            msg += f" (latest version held ended {latest_end.isoformat()})"
        super().__init__(msg)


def _rules_dir() -> Path:
    env = os.environ.get("SENTI_RULES_DIR")
    if env:
        return Path(env)
    for parent in Path(__file__).resolve().parents:
        candidate = parent / "fee" / "jurisdictions"
        if candidate.is_dir():
            return candidate
    return Path("/app/fee/jurisdictions")


def _parse(d: Optional[str]) -> Optional[date]:
    return datetime.strptime(d, "%Y-%m-%d").date() if d else None


def _key(jurisdiction: str) -> str:
    return jurisdiction.strip().lower().replace(" ", "_")


@lru_cache(maxsize=None)
def rule_versions(jurisdiction: str) -> tuple:
    """Every pack held for a jurisdiction, oldest first (empty tuple if none). Each is the parsed JSON dict."""
    folder = _rules_dir() / _key(jurisdiction)
    if not folder.is_dir():
        return ()
    packs = []
    for f in sorted(folder.glob("rules_*.json")):
        pack = json.loads(f.read_text(encoding="utf-8"))
        pack["_valid_from"] = _parse(pack["effective_from"])
        pack["_valid_to"] = _parse(pack.get("valid_to"))
        packs.append(pack)
    packs.sort(key=lambda p: p["_valid_from"])
    for a, b in zip(packs, packs[1:]):
        if a["_valid_to"] is None or a["_valid_to"] >= b["_valid_from"]:
            raise ValueError(f"{jurisdiction}: rule versions {a['version']} and {b['version']} overlap")
    return tuple(packs)


def select_pack(jurisdiction: str, as_of: Optional[date] = None) -> dict:
    """The pack in force on `as_of` (today when omitted). Raises NoRuleError when none is."""
    as_of = as_of or date.today()
    if isinstance(as_of, str):
        as_of = _parse(as_of)
    packs = rule_versions(jurisdiction)
    for p in packs:
        if p["_valid_from"] <= as_of and (p["_valid_to"] is None or as_of <= p["_valid_to"]):
            return p
    raise NoRuleError(_key(jurisdiction), as_of,
                      packs[0]["_valid_from"] if packs else None,
                      packs[-1]["_valid_to"] if packs else None)


def get_rules(jurisdiction: str, as_of: Optional[date] = None) -> dict:
    return select_pack(jurisdiction, as_of)["rules"]
