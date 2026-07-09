"""
evaluation/ - per the brain/shujaa/ architecture: "Benchmarks reasoning
quality, response quality, accuracy, latency, safety, hallucination rates,
regression testing, and overall cognitive performance."

models/senti_ml/training/evaluate.py already does the real work - loads
data/senti_v2_eval.jsonl (720 examples), runs each through the active
model backend, scores format compliance / intent match / domain match /
content overlap. This module is a clean programmatic wrapper around it:
no argparse, no print()-based reporting, no sys.exit() on failure - just
an async function that returns a result dict, for callers (eventually
cognitive_core/'s regression checks, a CI step, a future dashboard) that
want the numbers, not a CLI's stdout. evaluate.py's own CLI stays exactly
as-is for interactive/manual use; this doesn't replace it, it wraps the
same underlying pieces (aggregate_results, load_eval_set, run_one), which
were kept importable specifically so this wrapper wouldn't have to
duplicate the scoring logic.
"""
import asyncio
import sys
from pathlib import Path
from typing import Optional

_TRAINING_DIR = Path(__file__).parent.parent.parent.parent / "models" / "senti_ml" / "training"
if str(_TRAINING_DIR) not in sys.path:
    sys.path.insert(0, str(_TRAINING_DIR))

from evaluate import (  # noqa: E402
    DATA_DIR,
    load_eval_set,
    run_one,
    aggregate_results,
)
from adapters import get_backend  # noqa: E402


class EvaluationError(Exception):
    pass


async def run_evaluation(
    domain:      Optional[str] = None,
    limit:       Optional[int] = None,
    concurrency: int = 4,
    timeout_secs: float = 30.0,
) -> dict:
    """Runs the real eval set (or a filtered/limited subset) against
    whichever backend adapters.get_backend() currently resolves to, and
    returns the aggregated summary dict - same shape evaluate.py's CLI
    writes to eval_report.json's "summary" key, so a caller comparing
    results across runs (this function vs. the CLI) is comparing
    identically-computed numbers.

    Raises EvaluationError if the eval data file is missing, no examples
    match the filter, or the backend fails its own health check - the
    three CLI failure modes evaluate.py handles with sys.exit(1), turned
    into a catchable exception instead since this is meant to be called
    from other code, not a terminal."""
    eval_path = DATA_DIR / "senti_v2_eval.jsonl"
    if not eval_path.exists():
        raise EvaluationError(
            f"{eval_path} not found. Run models/senti_ml/training/build_dataset.py first."
        )

    examples = load_eval_set(eval_path, domain, limit)
    if not examples:
        raise EvaluationError(f"No eval examples matched (domain={domain}, limit={limit}).")

    backend = get_backend()
    if not await backend.health():
        raise EvaluationError(
            f"Backend '{backend.name}' failed its health check - is it running and reachable?"
        )

    sem = asyncio.Semaphore(concurrency)
    results = await asyncio.gather(*[run_one(backend, ex, timeout_secs, sem) for ex in examples])

    return aggregate_results(backend.name, list(results))


async def quick_check(domain: Optional[str] = None, limit: int = 20) -> bool:
    """Convenience for a fast sanity check (e.g. after swapping a model
    backend, or in a pre-deploy smoke test) rather than the full 720-example
    run. Returns True if format compliance is at least minimally present
    (>0%) - deliberately a weak bar, since this is meant to catch "the
    backend is completely broken / not returning the expected shape at
    all", not to be a quality gate. Use run_evaluation() directly and
    inspect the real numbers for anything that needs an actual threshold."""
    summary = await run_evaluation(domain=domain, limit=limit)
    return (summary["format_compliance_pct"] or 0) > 0
