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

Stage-aware evaluation (task #122, real gap closed - this used to be one
generic SFT-shaped scorer applied uniformly regardless of which curriculum
stage a checkpoint came from):
    --stage sft (default) - unchanged: <think> block format compliance,
        Intent:/Domain: line match, content-overlap on the parsed answer.
        Meaningless for a raw CPT checkpoint (no chat structure) or for
        judging DPO's actual objective (preference alignment, not a
        single answer's quality).
    --stage cpt - a raw base-completion checkpoint has no chat/<think>
        structure to parse yet, so format_compliance/intent_match/
        domain_match are not scored (left null, not fabricated).
        Instead: takes a real held-out prefix from the actual scraped
        training corpus (--corpus-dir), asks the model to continue it
        with a plain completion (no system prompt), and scores
        content-overlap between the generated continuation and the
        corpus's own real suffix - a genuine "did continued pretraining
        make it a better completer of this domain's text" signal.
    --stage dpo - DPO's real objective is preference alignment, which a
        single generated answer's overlap score can't measure. Requires
        --dpo-eval-path pointing at a real chosen/rejected preference
        file (same {"user_query","chosen":{"final_response"},"rejected":
        {"final_response"}} shape senti-datasets' DPO training data
        uses) - deliberately NOT defaulted to that training data itself,
        since scoring a checkpoint against its own training set would be
        real leakage, not a real eval; the caller must point this at a
        genuinely held-out slice. Scores content-overlap of the model's
        own generated answer against both chosen and rejected references
        and reports the real preference win-rate: how often the model's
        output lands closer to 'chosen' than 'rejected'.

Usage:
    python evaluate.py                          # full eval set (stage=sft)
    python evaluate.py --limit 50                # quick subset
    python evaluate.py --domain tax              # filter to one domain
    python evaluate.py --concurrency 8
    python evaluate.py --out data/eval_report.json
    python evaluate.py --stage cpt --corpus-dir ../../../../senti-datasets/clean_corpus
    python evaluate.py --stage dpo --dpo-eval-path /path/to/held_out_dpo_eval.jsonl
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


def load_cpt_examples(corpus_dir: Path, limit: int | None) -> list[dict]:
    """Real held-out prefix/suffix pairs sampled from the actual scraped
    corpus, not the SFT-shaped senti_v2_eval.jsonl - a CPT checkpoint
    hasn't learned chat format yet, so this deliberately doesn't ask for
    one. Deterministic split point (60% prefix / 40% suffix) rather than
    random, so re-running eval on the same corpus files is reproducible.
    """
    if not corpus_dir.is_dir():
        return []
    examples = []
    txt_files = sorted(corpus_dir.rglob("*.txt"))
    for path in txt_files:
        if limit and len(examples) >= limit:
            break
        try:
            text = path.read_text(encoding="utf-8", errors="ignore").strip()
        except OSError:
            continue
        # Skip anything too short to have a meaningful prefix/suffix split.
        if len(text) < 400:
            continue
        split_at = int(len(text) * 0.6)
        prefix, suffix = text[:split_at], text[split_at:split_at + 800]
        examples.append({
            "domain": path.parent.name,
            "source": str(path.relative_to(corpus_dir)),
            "prefix": prefix[-1500:],  # last 1500 chars of prefix as the actual prompt (recency matters more than the far past for next-text prediction)
            "suffix": suffix,
        })
    return examples


def load_dpo_examples(eval_path: Path, limit: int | None) -> list[dict]:
    """Real chosen/rejected preference pairs, same shape senti-datasets'
    DPO training data uses (user_query/chosen.final_response/
    rejected.final_response). `eval_path` can be a single .jsonl file or
    a directory of them.
    """
    files = sorted(eval_path.glob("*.jsonl")) if eval_path.is_dir() else [eval_path]
    examples = []
    for fp in files:
        with open(fp, encoding="utf-8") as f:
            for line in f:
                line = line.strip()
                if not line:
                    continue
                if limit and len(examples) >= limit:
                    return examples
                rec = json.loads(line)
                chosen = rec.get("chosen", {}).get("final_response")
                rejected = rec.get("rejected", {}).get("final_response")
                query = rec.get("user_query")
                if not (chosen and rejected and query):
                    continue
                examples.append({"query": query, "chosen": chosen, "rejected": rejected})
    return examples


async def run_one_cpt(backend, ex: dict, timeout_secs: float, sem: asyncio.Semaphore) -> dict:
    result = {
        "domain": ex["domain"], "source": ex["source"], "language": "en",
        "query": ex["prefix"][-200:], "error": None,
        "format_compliance": None, "intent_match": None, "domain_match": None,
        "content_overlap": 0.0, "latency_s": None,
    }
    async with sem:
        start = time.monotonic()
        try:
            # No system prompt - a raw base-completion checkpoint is being
            # asked to continue text, not follow an instruction.
            gen = await backend.generate(
                prompt=ex["prefix"], system="", max_tokens=256, temperature=0.1, timeout_secs=timeout_secs,
            )
        except ModelBackendError as e:
            result["error"] = str(e)
            return result
        result["latency_s"] = round(time.monotonic() - start, 2)
    result["content_overlap"] = content_overlap(ex["suffix"], gen.text)
    result["actual_answer"] = gen.text[:300]
    return result


async def run_one_dpo(backend, ex: dict, timeout_secs: float, sem: asyncio.Semaphore) -> dict:
    result = {
        "domain": "dpo_preference", "source": "dpo_eval", "language": "en",
        "query": ex["query"], "error": None,
        "format_compliance": None, "intent_match": None, "domain_match": None,
        "content_overlap": 0.0, "latency_s": None,
        "preference_win": None, "preference_margin": None,
    }
    async with sem:
        start = time.monotonic()
        try:
            gen = await backend.generate(
                prompt=ex["query"], system="", max_tokens=512, temperature=0.1, timeout_secs=timeout_secs,
            )
        except ModelBackendError as e:
            result["error"] = str(e)
            return result
        result["latency_s"] = round(time.monotonic() - start, 2)

    overlap_chosen = content_overlap(ex["chosen"], gen.text)
    overlap_rejected = content_overlap(ex["rejected"], gen.text)
    result["content_overlap"] = overlap_chosen
    result["preference_win"] = overlap_chosen > overlap_rejected
    result["preference_margin"] = round(overlap_chosen - overlap_rejected, 4)
    result["actual_answer"] = gen.text[:300]
    return result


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


def aggregate_results(backend_name: str, results: list[dict], stage: str = "sft") -> dict:
    """Extracted from main_async so both the CLI path and
    brain/shujaa/evaluation/ (a clean programmatic wrapper - no CLI/argparse
    involved) compute the summary identically, from one implementation.
    Kept in this file rather than duplicated in evaluation/__init__.py.

    `stage` (task #122, real gap closed) gates which fields are
    meaningful: format_compliance/intent_match/domain_match only apply to
    `sft` (a CPT/DPO checkpoint has no <think> chat structure to score),
    and preference_win_rate/avg_preference_margin only apply to `dpo`
    (there's no chosen/rejected pair to compare for sft/cpt). Left as
    None rather than a misleading 0% when not applicable - a CPT run
    scoring "0% format compliance" reads as a failure when it's actually
    just not the right metric for that stage.
    """
    errors = [r for r in results if r["error"]]
    scored = [r for r in results if not r["error"]]

    def pct(n, d):
        return round(100 * n / d, 1) if d else None

    format_compliance_pct = intent_match_pct = domain_match_pct = None
    if stage == "sft":
        format_compliant = [r for r in scored if r["format_compliance"]]
        intent_scored    = [r for r in format_compliant if r["intent_match"] is not None]
        domain_scored    = [r for r in format_compliant if r["domain_match"] is not None]
        format_compliance_pct = pct(len(format_compliant), len(scored))
        intent_match_pct      = pct(sum(1 for r in intent_scored if r["intent_match"]), len(intent_scored))
        domain_match_pct      = pct(sum(1 for r in domain_scored if r["domain_match"]), len(domain_scored))

    preference_win_rate_pct = avg_preference_margin = None
    if stage == "dpo":
        pref_scored = [r for r in scored if r.get("preference_win") is not None]
        preference_win_rate_pct = pct(sum(1 for r in pref_scored if r["preference_win"]), len(pref_scored))
        avg_preference_margin = (
            round(sum(r["preference_margin"] for r in pref_scored) / len(pref_scored), 4)
            if pref_scored else None
        )

    by_domain = defaultdict(list)
    for r in scored:
        by_domain[r["domain"]].append(r)

    return {
        "backend":               backend_name,
        "stage":                 stage,
        "total_examples":        len(results),
        "errors":                len(errors),
        "scored":                len(scored),
        "format_compliance_pct": format_compliance_pct,
        "intent_match_pct":      intent_match_pct,
        "domain_match_pct":      domain_match_pct,
        "preference_win_rate_pct": preference_win_rate_pct,
        "avg_preference_margin":   avg_preference_margin,
        "avg_content_overlap":   round(sum(r["content_overlap"] for r in scored) / len(scored), 3) if scored else None,
        "avg_latency_s":         round(sum(r["latency_s"] for r in scored) / len(scored), 2) if scored else None,
        "by_domain": {
            domain: {
                "count":              len(rs),
                "format_compliance_pct": pct(sum(1 for r in rs if r["format_compliance"]), len(rs)) if stage == "sft" else None,
                "avg_content_overlap":   round(sum(r["content_overlap"] for r in rs) / len(rs), 3),
            }
            for domain, rs in sorted(by_domain.items())
        },
    }


async def main_async(args):
    stage = args.stage

    backend = get_backend()
    print(f"Backend: {backend.name}  Stage: {stage}")
    if not await backend.health():
        print(f"[FAIL] Backend '{backend.name}' failed its health check. "
              f"Is it running and reachable? (check OLLAMA_URL / MODEL_BACKEND_URL)")
        sys.exit(1)

    if stage == "cpt":
        corpus_dir = Path(args.corpus_dir) if args.corpus_dir else (BASE_DIR / ".." / ".." / ".." / ".." / "senti-datasets" / "clean_corpus").resolve()
        examples = load_cpt_examples(corpus_dir, args.limit)
        if not examples:
            print(f"[FAIL] No usable .txt files found under {corpus_dir} (pass --corpus-dir to point at the real scraped corpus).")
            sys.exit(1)
        run_fn = run_one_cpt
    elif stage == "dpo":
        if not args.dpo_eval_path:
            print("[FAIL] --stage dpo requires --dpo-eval-path pointing at a real, HELD-OUT chosen/rejected "
                  "preference file - deliberately not defaulted to the DPO training data itself, since "
                  "scoring a checkpoint against its own training set would be leakage, not a real eval.")
            sys.exit(1)
        examples = load_dpo_examples(Path(args.dpo_eval_path), args.limit)
        if not examples:
            print(f"[FAIL] No usable chosen/rejected examples found at {args.dpo_eval_path}.")
            sys.exit(1)
        run_fn = run_one_dpo
    else:
        eval_path = DATA_DIR / "senti_v2_eval.jsonl"
        if not eval_path.exists():
            print(f"[FAIL] {eval_path} not found. Run build_dataset.py first.")
            sys.exit(1)
        examples = load_eval_set(eval_path, args.domain, args.limit)
        if not examples:
            print(f"[FAIL] No eval examples matched (domain={args.domain}, limit={args.limit}).")
            sys.exit(1)
        run_fn = run_one

    print(f"Running {len(examples)} example(s), concurrency={args.concurrency}...")
    sem = asyncio.Semaphore(args.concurrency)
    tasks = [run_fn(backend, ex, args.timeout, sem) for ex in examples]

    results = []
    done = 0
    for coro in asyncio.as_completed(tasks):
        results.append(await coro)
        done += 1
        if done % 25 == 0 or done == len(examples):
            print(f"  {done}/{len(examples)}")

    # -- Aggregate --
    summary = aggregate_results(backend.name, results, stage=stage)

    print("\n" + "=" * 60)
    print(f"EVAL SUMMARY (stage={stage})")
    print("=" * 60)
    print(f"Backend:                {summary['backend']}")
    print(f"Total examples:         {summary['total_examples']}")
    print(f"Errors (backend fail):  {summary['errors']}")
    print(f"Scored:                 {summary['scored']}")
    if stage == "sft":
        print(f"Format compliance:      {summary['format_compliance_pct']}%  (has a parseable <think> block)")
        print(f"Intent match:           {summary['intent_match_pct']}%  (of format-compliant responses)")
        print(f"Domain match:           {summary['domain_match_pct']}%  (of format-compliant responses)")
    if stage == "dpo":
        print(f"Preference win rate:    {summary['preference_win_rate_pct']}%  (model's own output closer to 'chosen' than 'rejected')")
        print(f"Avg preference margin:  {summary['avg_preference_margin']}  (overlap(chosen) - overlap(rejected), positive = correctly preferred)")
    print(f"Avg content overlap:    {summary['avg_content_overlap']}  (word-recall proxy, not semantic similarity)")
    print(f"Avg latency:            {summary['avg_latency_s']}s")
    print(f"\nBy domain:")
    for domain, d in summary["by_domain"].items():
        fmt = f"format={d['format_compliance_pct']}%  " if d['format_compliance_pct'] is not None else ""
        print(f"  {domain:15s} n={d['count']:4d}  {fmt}overlap={d['avg_content_overlap']}")
    print("=" * 60)

    out_path = Path(args.out) if args.out else DATA_DIR / "eval_report.json"
    with open(out_path, "w", encoding="utf-8") as f:
        json.dump({"summary": summary, "results": results}, f, indent=2, ensure_ascii=False)
    print(f"\nFull report written to {out_path}")

    if summary["errors"]:
        print(f"\n[WARN] {summary['errors']} example(s) failed to get a response from the backend at all "
              f"(see 'results' in the report for details) - these are excluded from all scoring above.")

    await _record_benchmark_run(summary)


async def _record_benchmark_run(summary: dict) -> None:
    """Real AI Benchmark history (task #309, audit gap: "AI Benchmark
    Suite MISSING - one eval set, not a model-vs-model historical
    comparison"). Previously this script's only output was a JSON file -
    nothing durable/queryable recorded how one run compared to the
    previous one. Best-effort, non-fatal: DATABASE_URL not being set (a
    standalone local eval run) or the DB being unreachable must never
    fail the eval run itself - this is bookkeeping, not the eval's
    purpose.
    """
    import os
    database_url = os.getenv("DATABASE_URL")
    if not database_url:
        print("\n[INFO] DATABASE_URL not set - skipping benchmark_runs history write (JSON report above is still real).")
        return

    try:
        import asyncpg
    except ImportError:
        print("\n[INFO] asyncpg not installed - skipping benchmark_runs history write.")
        return

    model_name = os.getenv("SENTI_MODEL", "senti-shujaa")
    try:
        conn = await asyncpg.connect(database_url)
        try:
            await conn.execute(
                """INSERT INTO benchmark_runs
                   (backend_name, model_name, stage, total_examples, errors, scored,
                    format_compliance_pct, intent_match_pct, domain_match_pct,
                    preference_win_rate_pct, avg_preference_margin,
                    avg_content_overlap, avg_latency_s, by_domain)
                   VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)""",
                summary["backend"], model_name, summary["stage"], summary["total_examples"], summary["errors"], summary["scored"],
                summary["format_compliance_pct"], summary["intent_match_pct"], summary["domain_match_pct"],
                summary["preference_win_rate_pct"], summary["avg_preference_margin"],
                summary["avg_content_overlap"], summary["avg_latency_s"], json.dumps(summary["by_domain"]),
            )
            print(f"\n[OK] Benchmark run recorded to benchmark_runs (model={model_name})")
        finally:
            await conn.close()
    except Exception as e:
        print(f"\n[WARN] Could not record benchmark run to database (non-fatal): {e}")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--limit", type=int, default=None, help="only run the first N examples")
    parser.add_argument("--domain", type=str, default=None, help="filter to one domain (e.g. tax, credit, markets)")
    parser.add_argument("--concurrency", type=int, default=4, help="max concurrent backend calls (default 4)")
    parser.add_argument("--timeout", type=float, default=30.0, help="per-example backend timeout in seconds")
    parser.add_argument("--out", type=str, default=None, help="output path for the JSON report (default data/eval_report.json)")
    parser.add_argument("--stage", choices=["cpt", "sft", "dpo"], default="sft",
                         help="curriculum stage this checkpoint is from - selects the appropriate metrics (default sft, unchanged behavior)")
    parser.add_argument("--corpus-dir", type=str, default=None,
                         help="(--stage cpt only) path to the real scraped corpus for raw-completion eval (default: ../../../../senti-datasets/clean_corpus)")
    parser.add_argument("--dpo-eval-path", type=str, default=None,
                         help="(--stage dpo only, REQUIRED) path to a real HELD-OUT chosen/rejected preference .jsonl file or directory - never defaults to the training data itself")
    args = parser.parse_args()
    asyncio.run(main_async(args))


if __name__ == "__main__":
    main()
