"""
ai_lab/synthetic_data/ - per CHARTER.md: the synthetic-generation stage of
the training pipeline. Thin facade over models/senti_ml/training/generators/
(fee_generator.py, safety_generator.py, domain_generator.py) - same
rationale as ai_lab/datasets/: the real, tested generators (98,652 domain
examples across all 19 canonical domains, each computed/varied
combinatorially rather than hardcoded - see domain_generator.py's own
docstring) predate this folder and stay there; this re-exports them so
`ai_lab.synthetic_data` is a valid single import surface for "how do I
generate more training examples" without duplicating the generation logic.
"""
import sys
from pathlib import Path

_TRAINING_DIR = Path(__file__).resolve().parents[2] / "models" / "senti_ml" / "training"
if str(_TRAINING_DIR) not in sys.path:
    sys.path.insert(0, str(_TRAINING_DIR))

from generators.fee_generator import generate_all_fee_examples        # noqa: E402
from generators.safety_generator import generate_all_safety_examples  # noqa: E402
from generators.domain_generator import (                             # noqa: E402
    generate_all_domain_examples, DOMAIN_SPECS, TARGET_PER_DOMAIN,
)

__all__ = [
    "generate_all_fee_examples", "generate_all_safety_examples",
    "generate_all_domain_examples", "DOMAIN_SPECS", "TARGET_PER_DOMAIN",
]
