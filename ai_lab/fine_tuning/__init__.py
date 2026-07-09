"""
ai_lab/fine_tuning/ - per CHARTER.md: kicking off the actual Kaggle
CPT->SFT->DPO curriculum run. Two real pieces exist today, both predating
this folder:

  1. models/senti_ml/training/upload_to_kaggle.py - pushes the built
     dataset (data/senti_v2_train.jsonl, senti_v2_eval.jsonl) to Kaggle as
     a versioned dataset the training notebook consumes.
  2. brain/shujaa/ollama/build_model.py - builds the `senti-shujaa` Ollama
     tag from either a bootstrap base model (for testing, see
     brain/shujaa/ollama/Modelfile) or a real trained checkpoint once one
     exists.

upload_to_kaggle.py is NOT imported directly here (unlike ai_lab/datasets/
and ai_lab/evaluations/) because it executes its file checks and dataset
stat loading at module import time, not inside a function - importing it
would run that logic as a side effect of merely importing this package,
which is the wrong contract for a library facade. upload() below invokes
it the way it's actually meant to run: as a script.
"""
import subprocess
import sys
from pathlib import Path

_TRAINING_DIR = Path(__file__).resolve().parents[2] / "models" / "senti_ml" / "training"
_UPLOAD_SCRIPT = _TRAINING_DIR / "upload_to_kaggle.py"
_BUILD_MODEL_SCRIPT = (
    Path(__file__).resolve().parents[2] / "brain" / "shujaa" / "ollama" / "build_model.py"
)


def upload_dataset() -> int:
    """Runs upload_to_kaggle.py as a subprocess (requires ~/.kaggle/kaggle.json
    to already be configured - see that script's own docstring). Returns
    the process's exit code; does not raise on a non-zero exit, since a
    missing Kaggle credential file is an expected/recoverable failure a
    caller should handle explicitly, not an exception to catch."""
    result = subprocess.run([sys.executable, str(_UPLOAD_SCRIPT)], cwd=str(_TRAINING_DIR))
    return result.returncode


def build_ollama_tag(from_model: str, tag: str = "senti-shujaa") -> int:
    """Runs build_model.py --from <from_model> --tag <tag> as a subprocess.
    `from_model` is either a base model already in Ollama's library (e.g.
    "qwen2.5:7b", for bootstrap/testing - this is how the currently
    registered models/registry 0.1.0-bootstrap entry was built) or a path
    to a real GGUF checkpoint once training produces one."""
    result = subprocess.run(
        [sys.executable, str(_BUILD_MODEL_SCRIPT), "--from", from_model, "--tag", tag],
        cwd=str(_BUILD_MODEL_SCRIPT.parent),
    )
    return result.returncode


__all__ = ["upload_dataset", "build_ollama_tag"]
