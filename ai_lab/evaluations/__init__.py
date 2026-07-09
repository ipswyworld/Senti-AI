"""
ai_lab/evaluations/ - per CHARTER.md: the per-stage evaluation suites the
Track 4 backlog calls for. Thin facade over
models/senti_ml/training/evaluate.py, the model-quality eval runner
(format_compliance / intent_match / domain_match / content_overlap
scoring against data/senti_v2_eval.jsonl) - built and verified earlier
this session, same "don't duplicate a working pipeline" rationale as
ai_lab/datasets/ and ai_lab/synthetic_data/.

evaluate.py's CLI entry point (main(), driven by argparse) is intentionally
NOT re-exported here - it parses sys.argv, which isn't something a library
caller wants triggered by importing this module. Run it directly
(`python models/senti_ml/training/evaluate.py --domain tax`) for the CLI
path; import the functions below for programmatic use, e.g. to score a
models/registry/ candidate's eval_results before calling
registry.update_eval_results(version, results).
"""
import sys
from pathlib import Path

_TRAINING_DIR = Path(__file__).resolve().parents[2] / "models" / "senti_ml" / "training"
if str(_TRAINING_DIR) not in sys.path:
    sys.path.insert(0, str(_TRAINING_DIR))

from evaluate import (  # noqa: E402
    parse_response, content_overlap, significant_words,
    load_eval_set, aggregate_results,
)

__all__ = [
    "parse_response", "content_overlap", "significant_words",
    "load_eval_set", "aggregate_results",
]
