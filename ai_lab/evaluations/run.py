"""
CLI:  python -m ai_lab.evaluations.run --backend fake|openai_compatible

  # smoke the harness itself (no model):
  python -m ai_lab.evaluations.run --backend fake --fake-mode oracle
  python -m ai_lab.evaluations.run --backend fake --fake-mode bad

  # a served model (vLLM / TGI / llama.cpp server / LM Studio / hosted proxy):
  MODEL_BACKEND_URL=http://localhost:8000/v1 SENTI_MODEL=senti-shujaa \
      python -m ai_lab.evaluations.run --backend openai_compatible --out results.json

The openai_compatible backend reuses brain/shujaa/ml_workers/model_backends and
the same env vars (MODEL_BACKEND_URL, SENTI_MODEL, MODEL_BACKEND_API_KEY).
Exit code 1 if --fail-under is given and the overall score is below it.
"""
from __future__ import annotations

import argparse
import json
import os
import sys
from pathlib import Path
from typing import Optional

from .backends import make_fake, make_openai_compatible
from .cases import DEFAULT_CASES_PATH, dataset_sha256, load_cases
from .runner import run_eval

_TRAIN_DIR = Path(__file__).resolve().parents[2] / "models" / "senti_ml" / "training" / "data"


def _training_hashes() -> dict:
    out = {}
    for name in ("senti_v2_train.jsonl", "senti_v2_eval.jsonl"):
        p = _TRAIN_DIR / name
        if p.exists():
            out[name] = dataset_sha256(p)
    return out


def format_table(doc: dict) -> str:
    s = doc["summary"]
    lines = [f"model: {doc['model_id']}  backend: {doc['backend']}  at {doc['timestamp']}",
             f"golden set: {doc['dataset']['n_cases']} cases  sha256 {str(doc['dataset']['sha256'])[:16]}...",
             "", f"{'category':<24}{'n':>4}{'passed':>8}{'score %':>9}"]
    for cat, c in s["by_category"].items():
        lines.append(f"{cat:<24}{c['n']:>4}{c['passed']:>8}{c['score_pct']:>9.1f}")
    lines += ["", f"overall (macro over categories): {s['overall_score_pct']:.1f}%   "
                  f"micro: {s['micro_score_pct']:.1f}%   errors: {s['n_errors']}"]
    return "\n".join(lines)


def main(argv: Optional[list[str]] = None) -> int:
    ap = argparse.ArgumentParser(prog="python -m ai_lab.evaluations.run")
    ap.add_argument("--backend", choices=["fake", "openai_compatible"], required=True)
    ap.add_argument("--fake-mode", choices=["oracle", "bad", "refuse_all", "empty"], default="oracle")
    ap.add_argument("--base-url", default=os.getenv("MODEL_BACKEND_URL", ""))
    ap.add_argument("--model", default=os.getenv("SENTI_MODEL", "senti-shujaa"))
    ap.add_argument("--api-key", default=os.getenv("MODEL_BACKEND_API_KEY", ""))
    ap.add_argument("--cases", type=Path, default=DEFAULT_CASES_PATH)
    ap.add_argument("--categories", nargs="*", default=None)
    ap.add_argument("--limit", type=int, default=None)
    ap.add_argument("--max-tokens", type=int, default=512)
    ap.add_argument("--timeout", type=float, default=120.0)
    ap.add_argument("--hash-training-data", action="store_true",
                    help="also record sha256 of senti_v2_{train,eval}.jsonl in the results")
    ap.add_argument("--out", type=Path, default=None, help="write results JSON here")
    ap.add_argument("--fail-under", type=float, default=None)
    args = ap.parse_args(argv)

    cases = load_cases(args.cases, args.categories, args.limit)
    if args.backend == "fake":
        gen = make_fake(args.fake_mode, cases)
        model_id = getattr(gen, "model_id", "fake")
    else:
        if not args.base_url:
            ap.error("--backend openai_compatible needs --base-url or MODEL_BACKEND_URL")
        gen = make_openai_compatible(args.base_url, args.model, args.api_key,
                                     max_tokens=args.max_tokens, timeout_secs=args.timeout)
        model_id = args.model

    doc = run_eval(gen, cases, model_id=model_id, backend=args.backend, cases_path=args.cases,
                   training_data_hashes=_training_hashes() if args.hash_training_data else None)
    if args.out:
        args.out.parent.mkdir(parents=True, exist_ok=True)
        args.out.write_text(json.dumps(doc, indent=2, ensure_ascii=False), encoding="utf-8")
    print(format_table(doc))
    if args.fail_under is not None and doc["summary"]["overall_score_pct"] < args.fail_under:
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
