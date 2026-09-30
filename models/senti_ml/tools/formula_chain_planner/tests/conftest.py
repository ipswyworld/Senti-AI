"""Puts the repo root on sys.path so tests can import models.senti_ml.* the
same way `python -m models.senti_ml...` does (models/ has no __init__.py)."""
import sys
from pathlib import Path

_REPO_ROOT = Path(__file__).resolve().parents[5]
if str(_REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(_REPO_ROOT))
