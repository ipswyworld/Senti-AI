"""
ai_lab/experiments/ - per CHARTER.md: exploratory/pre-curriculum training
runs, distinct from the real production pipeline in ai_lab/datasets,
ai_lab/synthetic_data, and ai_lab/fine_tuning.

Thin facade over models/senti_ml/training/superpacks/train_superpacks.py -
an earlier, domain-by-domain ("superpack") training experiment that
predates the current unified dataset/curriculum approach. Kept importable
here as a real historical experiment, not deleted and not presented as
the current training path - see superpack_training_results.json
alongside it in the same folder for what that run actually produced.
"""
import sys
from pathlib import Path

_SUPERPACKS_DIR = (
    Path(__file__).resolve().parents[2] / "models" / "senti_ml" / "training" / "superpacks"
)
if str(_SUPERPACKS_DIR) not in sys.path:
    sys.path.insert(0, str(_SUPERPACKS_DIR))

from train_superpacks import load_domain_data, train_domain, train_all  # noqa: E402

__all__ = ["load_domain_data", "train_domain", "train_all"]
