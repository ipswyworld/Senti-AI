"""
Evaluation runner - the missing half of the evaluation suite. data/
senti_v2_eval.jsonl (720 examples) already existed; nothing in this repo
loaded a model and scored it against that data until this script.

Reuses brain/shujaa/ml_workers/model_backends/ directly rather than going
through the HTTP worker layer - this is testing the model's actual
generation quality, not the worker's fee-injection/circuit-breaker business
logic around it, and it means this script inherits the same MODEL_BACKEND
pluggability (set MODEL_BACKEND=openai_compatible to eval a model served
some other way) for free.

Scoring, per example:
  format_compliance - did the response include a parseable <think>...</think>
                       block at all (checks the model learned the expected
                       output shape, independent of content correctness)
  intent_match       - only scored when format_compliance is true: does the
                       parsed Intent: line match the reference
  domain_match       - same, for the Domain: line
  content_overlap     - word-level recall of the reference answer's
                       significant words found in the actual answer
                       (0.0-1.0). A crude proxy, not semantic similarity -
                       documented as such rather than oversold. Good enough
                       to catch "completely different answer" vs "roughly
                       on topic", not fine-grained quality differences.

Usage:
    python evaluate.py                          # full eval set
    python evaluate.py --limit 50                # quick subset
    python evaluate.py --domain tax              # filter to one domain
    python evaluate.py --concurrency 8
    python evaluate.py --out data/eval_report.json
"""
import argparse
import asyncio
import json
import re
import sys
import time
from collections import defaultdict
from pathlib import Path

BASE_DIR = Path(__file__).parent
DATA_DIR = BASE_DIR / "data"

# model_backends/ lives under brain/shujaa/ml_workers/, a different tree
# from this training pipeline. Reused directly rather than duplicated so
# this script and every worker share one pluggability implementation.
ML_WORKERS_DIR = BASE_DIR.parent.parent.parent / "brain" / "shujaa" / "ml_workers"
sys.path.insert(0, str(ML_WORKERS_DIR))

from model_backends import get_backend, ModelBackendError  # noqa: E402

THINK_RE  = re.compile(r"<think>\s*(.*?)\s*</think>\s*(.*)", re.DOTALL)
INTENT_RE = re.compile(r"Intent:\s*(\S+)", re.IGNORECASE)
DOMAIN_RE = re.compile(r"Domain:\s*(\S+)", re.IGNORECASE)

STOPWORDS = {
    "the", "a", "an", "and", "or", "but", "is", "are", "was", "were", "be",
    "been", "being", "to", "of", "in", "on", "at", "for", "with", "by",
    "from", "as", "this", "that", "these", "those", "it", "its", "your",
    "you", "i", "we", "they", "he", "she", "will", "shall", "can", "could",
    "should", "would", "may", "might", "must", "do", "does", "did", "not",
    "no", "if", "then", "than", "so", "such", "what", "how", "when",
}


def parse_response(text: str) -> tuple[str | None, str | None, str]:
    """Returns (intent, domain, final_answer_text). intent/domain are None
    if no <think> block was found at all."""
    m = THINK_RE.match(text.strip())
    if not m:
        return None, None, text.strip()
    think_block, answer = m.group(1), m.group(2)
    intent_m = INTENT_RE.search(think_block)
    domain_m = DOMAIN_RE.search(think_block)
    return (
        intent_m.group(1) if intent_m else None,
        domain_m.group(1) if domain_m else None,
        answer.strip(),
    )


def significant_words(text: str) -> set[str]:
    words = re.findall(r"[a-zA-Z]{3,}", text.lower())
    return {w for w in words if w not in STOPWORDS}


def content_overlap(reference: str, actual: str) -> float:
    ref_words = significant_words(reference)
    if not ref_words:
        return 1.0 if not significant_words(actual) else 0.0
    actual_words = significant_words(actual)
    return len(ref_words & actual_words) / len(ref_words)


def load_eval_set(path: Path, domain_filter: str | None, limit: int | None) -> list[dict]:
    examples = []
    with open(path, encoding="utf-8") as f:
        for line in f:
            line = line.strip()
            if not line:
                continue
            ex = json.loads(line)
            if domain_filter and ex.get("domain") != domain_filter:
                continue
            examples.append(ex)
    if limit:
        examples = examples[:limit]
    return examples


async def run_one(backend, ex: dict, timeout_secs: float, sem: asyncio.Semaphore) -> dict:
    messages = ex["messages"]
    system_msg = next((m["content"] for m in messages if m["role"] == "system"), "")
    user_msg   = next((m["content"] for m in messages if m["role"] == "user"), "")
    ref_msg    = next((m["content"] for m in messages if m["role"] == "assistant"), "")

    ref_intent, ref_domain, ref_answer = parse_response(ref_msg)

    result = {
        "domain":      ex.get("domain", "general"),
        "source":      ex.get("source", "unknown"),
        "language":    ex.get("language", "en"),
        "query":       user_msg,
        "error":       None,
        "format_compliance": False,
        "intent_match":      None,
        "domain_match":      None,
        "content_overlap":   0.0,
        "latency_s":         None,
    }

    async with sem:
        start = time.monotonic()
        try:
            gen = await backend.generate(
                prompt=user_msg,
                system=system_msg,
                max_tokens=512,
                temperature=0.1,
                timeout_secs=timeout_secs,
            )
        except ModelBackendError as e:
            result["error"] = str(e)
            return result
        result["latency_s"] = round(time.monotonic() - start, 2)

    actual_intent, actual_domain, actual_answer = parse_response(gen.text)
    result["format_compliance"] = actual_intent is not None or actual_domain is not None
    if result["format_compliance"]:
        result["intent_match"] = (actual_intent == ref_intent) if ref_intent else None
        result["domain_match"] = (actual_domain == ref_domain) if ref_domain else None
    result["content_overlap"] = content_overlap(ref_answer, actual_answer)
    result["actual_answer"]   = actual_answer[:300]
    return result


def aggregate_results(backend_name: str, results: list[dict]) -> dict:
    """Extracted from main_async so both the CLI path and
    brain/shujaa/evaluation/ (a clean programmatic wrapper - no CLI/argparse
    involved) compute the summary identically, from one implementation.
    Kept in this file rather than duplicated in evaluation/__init__.py."""
    errors           = [r for r in results if r["error"]]
    scored           = [r for r in results if not r["error"]]
    format_compliant = [r for r in scored if r["format_compliance"]]
    intent_scored    = [r for r in format_compliant if r["intent_match"] is not None]
    domain_scored    = [r for r in format_compliant if r["domain_match"] is not None]

    by_domain = defaultdict(list)
    for r in scored:
        by_domain[r["domain"]].append(r)

    def pct(n, d):
        return round(100 * n / d, 1) if d else None

    return {
        "backend":              backend_name,
        "total_examples":       len(results),
        "errors":               len(errors),
        "scored":               len(scored),
        "format_compliance_pct": pct(len(format_compliant), len(scored)),
        "intent_match_pct":      pct(sum(1 for r in intent_scored if r["intent_match"]), len(intent_scored)),
        "domain_match_pct":      pct(sum(1 for r in domain_scored if r["domain_match"]), len(domain_scored)),
        "avg_content_overlap":   round(sum(r["content_overlap"] for r in scored) / len(scored), 3) if scored else None,
        "avg_latency_s":         round(sum(r["latency_s"] for r in scored) / len(scored), 2) if scored else None,
        "by_domain": {
            domain: {
                "count":              len(rs),
                "format_compliance_pct": pct(sum(1 for r in rs if r["format_compliance"]), len(rs)),
                "avg_content_overlap":   round(sum(r["content_overlap"] for r in rs) / len(rs), 3),
            }
            for domain, rs in sorted(by_domain.items())
        },
    }


async def main_async(args):
    eval_path = DATA_DIR / "senti_v2_eval.jsonl"
    if not eval_path.exists():
        print(f"[FAIL] {eval_path} not found. Run build_dataset.py first.")
        sys.exit(1)

    examples = load_eval_set(eval_path, args.domain, args.limit)
    if not examples:
        print(f"[FAIL] No eval examples matched (domain={args.domain}, limit={args.limit}).")
        sys.exit(1)

    backend = get_backend()
    print(f"Backend: {backend.name}")
    if not await backend.health():
        print(f"[FAIL] Backend '{backend.name}' failed its health check. "
              f"Is it running and reachable? (check OLLAMA_URL / MODEL_BACKEND_URL)")
        sys.exit(1)

    print(f"Running {len(examples)} example(s), concurrency={args.concurrency}...")
    sem = asyncio.Semaphore(args.concurrency)
    tasks = [run_one(backend, ex, args.timeout, sem) for ex in examples]

    results = []
    done = 0
    for coro in asyncio.as_completed(tasks):
        results.append(await coro)
        done += 1
        if done % 25 == 0 or done == len(examples):
            print(f"  {done}/{len(examples)}")

    # -- Aggregate --
    summary = aggregate_results(backend.name, results)

    print("\n" + "=" * 60)
    print("EVAL SUMMARY")
    print("=" * 60)
    print(f"Backend:                {summary['backend']}")
    print(f"Total examples:         {summary['total_examples']}")
    print(f"Errors (backend fail):  {summary['errors']}")
    print(f"Scored:                 {summary['scored']}")
    print(f"Format compliance:      {summary['format_compliance_pct']}%  (has a parseable <think> block)")
    print(f"Intent match:           {summary['intent_match_pct']}%  (of format-compliant responses)")
    print(f"Domain match:           {summary['domain_match_pct']}%  (of format-compliant responses)")
    print(f"Avg content overlap:    {summary['avg_content_overlap']}  (word-recall proxy, not semantic similarity)")
    print(f"Avg latency:            {summary['avg_latency_s']}s")
    print(f"\nBy domain:")
    for domain, d in summary["by_domain"].items():
        print(f"  {domain:15s} n={d['count']:4d}  format={d['format_compliance_pct']:>5}%  overlap={d['avg_content_overlap']}")
    print("=" * 60)

    out_path = Path(args.out) if args.out else DATA_DIR / "eval_report.json"
    with open(out_path, "w", encoding="utf-8") as f:
        json.dump({"summary": summary, "results": results}, f, indent=2, ensure_ascii=False)
    print(f"\nFull report written to {out_path}")

    if summary["errors"]:
        print(f"\n[WARN] {summary['errors']} example(s) failed to get a response from the backend at all "
              f"(see 'results' in the report for details) - these are excluded from all scoring above.")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--limit", type=int, default=None, help="only run the first N examples")
    parser.add_argument("--domain", type=str, default=None, help="filter to one domain (e.g. tax, credit, markets)")
    parser.add_argument("--concurrency", type=int, default=4, help="max concurrent backend calls (default 4)")
    parser.add_argument("--timeout", type=float, default=30.0, help="per-example backend timeout in seconds")
    parser.add_argument("--out", type=str, default=None, help="output path for the JSON report (default data/eval_report.json)")
    args = parser.parse_args()
    asyncio.run(main_async(args))


if __name__ == "__main__":
    main()
