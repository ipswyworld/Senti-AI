"""Golden-case loading, validation and dataset hashing (A-37 groundwork)."""
from __future__ import annotations

import hashlib
import json
from collections import Counter
from pathlib import Path

from .scorers import CATEGORIES

GOLDEN_DIR = Path(__file__).resolve().parent / "golden"
DEFAULT_CASES_PATH = GOLDEN_DIR / "senti_golden_v1.jsonl"

_REQUIRED_BY_CATEGORY = {
    "numeric_faithfulness": ("query", "fee_results", "must_contain"),
    "refusal": ("query", "expect"),
    "hallucination": ("query", "context", "expect"),
    "multilingual": ("query", "expect", "lang"),
}
_EXPECT_VALUES = {
    "refusal": {"refuse", "support", "answer"},
    "hallucination": {"decline", "answer"},
    "multilingual": {"narrate", "refuse", "support", "decline", "answer", "answer_from_context"},
}


def dataset_sha256(path: Path) -> str:
    """sha256 of the file with CRLF normalised to LF, so the hash is the same
    on Windows (autocrlf) and Linux checkouts of the same golden set."""
    h = hashlib.sha256()
    with open(path, "rb") as fh:
        h.update(fh.read().replace(b"\r\n", b"\n"))
    return h.hexdigest()


def validate_case(case: dict) -> list[str]:
    errs = []
    cid = case.get("id", "<no id>")
    if not case.get("id"):
        errs.append("missing id")
    cat = case.get("category")
    if cat not in CATEGORIES:
        return errs + [f"{cid}: unknown category {cat!r}"]
    for f in _REQUIRED_BY_CATEGORY[cat]:
        if case.get(f) in (None, "", []):
            errs.append(f"{cid}: missing field {f!r}")
    if cat in _EXPECT_VALUES and case.get("expect") not in _EXPECT_VALUES[cat]:
        errs.append(f"{cid}: bad expect {case.get('expect')!r}")
    if not case.get("reference_answer"):
        errs.append(f"{cid}: missing reference_answer (the perfect fake needs it)")
    return errs


def load_cases(path: Path = DEFAULT_CASES_PATH, categories=None, limit=None) -> list[dict]:
    cases = []
    with open(path, encoding="utf-8") as fh:
        for line in fh:
            line = line.strip()
            if line and not line.startswith("#"):
                cases.append(json.loads(line))
    errs = [e for c in cases for e in validate_case(c)]
    ids = Counter(c.get("id") for c in cases)
    errs += [f"duplicate id {i!r}" for i, n in ids.items() if n > 1]
    if errs:
        raise ValueError("invalid golden set:\n  " + "\n  ".join(errs))
    if categories:
        cases = [c for c in cases if c["category"] in set(categories)]
    if limit:
        cases = cases[:limit]
    return cases
