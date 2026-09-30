"""Model-agnostic eval runner and results format (schema senti.llm_eval.v1)."""
from __future__ import annotations

import time
from collections import defaultdict
from datetime import datetime, timezone
from pathlib import Path
from typing import Callable, Optional

from .backends import Generator, case_prompt
from .cases import DEFAULT_CASES_PATH, dataset_sha256, load_cases
from .scorers import CATEGORIES, SCORER_VERSION, score_case

RESULT_SCHEMA = "senti.llm_eval.v1"
_RESPONSE_KEEP = 600


def run_cases(generate: Generator, cases: list[dict]) -> list[dict]:
    rows = []
    for case in cases:
        t0 = time.perf_counter()
        response, error = None, None
        try:
            response = generate(case_prompt(case))
        except Exception as exc:  # a dead backend must score 0, not crash the run
            error = f"{type(exc).__name__}: {exc}"
        latency_ms = round((time.perf_counter() - t0) * 1000, 2)
        res = score_case(case, response)
        rows.append({
            "id": case["id"], "category": case["category"], "lang": case.get("lang", "en"),
            "passed": res.passed, "score": res.score, "checks": res.checks, "details": res.details,
            "latency_ms": latency_ms, "error": error,
            "response": (response or "")[:_RESPONSE_KEEP],
        })
    return rows


def summarize(rows: list[dict]) -> dict:
    by_cat: dict[str, list[dict]] = defaultdict(list)
    for r in rows:
        by_cat[r["category"]].append(r)
    cats = {}
    for cat in CATEGORIES:
        rs = by_cat.get(cat, [])
        if not rs:
            continue
        cats[cat] = {"n": len(rs), "passed": sum(r["passed"] for r in rs),
                     "score_pct": round(100 * sum(r["score"] for r in rs) / len(rs), 2)}
    macro = round(sum(c["score_pct"] for c in cats.values()) / len(cats), 2) if cats else 0.0
    micro = round(100 * sum(r["score"] for r in rows) / len(rows), 2) if rows else 0.0
    return {"overall_score_pct": macro, "micro_score_pct": micro, "n_cases": len(rows),
            "n_passed": sum(r["passed"] for r in rows), "n_errors": sum(1 for r in rows if r["error"]),
            "by_category": cats}


def run_eval(generate: Generator, cases: Optional[list[dict]] = None, *,
             model_id: Optional[str] = None, backend: str = "custom",
             cases_path: Path = DEFAULT_CASES_PATH, training_data_hashes: Optional[dict] = None,
             now: Optional[Callable[[], datetime]] = None) -> dict:
    """Run `generate(prompt) -> str` over the golden cases and return the
    results document.  `now` is injectable for deterministic tests."""
    if cases is None:
        cases = load_cases(cases_path)
    rows = run_cases(generate, cases)
    ts = (now or (lambda: datetime.now(timezone.utc)))()
    doc = {
        "schema": RESULT_SCHEMA,
        "model_id": model_id or getattr(generate, "model_id", None) or "unknown",
        "backend": backend,
        "timestamp": ts.isoformat(),
        "scorer_version": SCORER_VERSION,
        "dataset": {
            "path": str(cases_path),
            "sha256": dataset_sha256(cases_path) if Path(cases_path).exists() else None,
            "n_cases": len(cases),
            "n_by_category": {c: sum(1 for x in cases if x["category"] == c) for c in CATEGORIES},
        },
        "summary": summarize(rows),
        "cases": rows,
    }
    if training_data_hashes:
        doc["training_data"] = training_data_hashes
    return doc
