"""
ai_lab/datasets/ - per CHARTER.md: "ai_lab/ = training pipeline/process."
This is the dataset-curation stage of that pipeline: loading scraped
documents, converting them to instruction-tuning examples, validating,
and writing the train/eval split.

Thin facade, not a reimplementation - the real, tested pipeline lives at
models/senti_ml/training/{build_dataset.py, converters/}, which predates
this folder's scaffolding and was built and verified (see the "Rebuild
synthetic domain generator..." commit: 98,717 examples, 0 dropped by
validation) before ai_lab/ had any content. Re-implementing it here would
create two copies of the same logic to keep in sync; this module imports
the real one via the same sys.path pattern build_dataset.py already uses
internally, so `ai_lab.datasets.build()` and
`models.senti_ml.training.build_dataset.build()` are the exact same code
path, not two.

The physical location (models/senti_ml/training/ vs here) is a real,
still-open inconsistency with CHARTER.md's stated split (models/ is
supposed to be pure artifact output, not pipeline code) - moving the
files themselves is real follow-up work; this facade makes ai_lab/ the
correct import surface today without forcing that riskier move before
it's needed.
"""
import sys
from pathlib import Path

_TRAINING_DIR = Path(__file__).resolve().parents[2] / "models" / "senti_ml" / "training"
if str(_TRAINING_DIR) not in sys.path:
    sys.path.insert(0, str(_TRAINING_DIR))

from build_dataset import (  # noqa: E402
    build, load_scraped_docs, convert_scraped_docs, balance_dataset,
    validate_example, DATA_DIR, MAX_FROM_SOURCE,
)
from converters.doc_to_instruction import convert_document  # noqa: E402

__all__ = [
    "build", "load_scraped_docs", "convert_scraped_docs", "balance_dataset",
    "validate_example", "convert_document", "DATA_DIR", "MAX_FROM_SOURCE",
]
