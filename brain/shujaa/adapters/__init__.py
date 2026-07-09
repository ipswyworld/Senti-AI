"""
adapters/ - Shujaa's boundary between cognitive code and underlying model/
embedding/vector-store implementations, per the brain/shujaa/ architecture.

This does NOT duplicate ml_workers/model_backends/ (Ollama + OpenAI-
compatible backend implementations, MODEL_BACKEND-selected) - that already
exists, is tested (see the mock-server tests run when it was built), and is
wired into 4 live FastAPI workers today. Building a second adapter layer
next to a working one is exactly the duplicate-effort trap this whole
brain/shujaa/ tree is meant to avoid, per the explicit framing that existing
implementations should end up "behind" these architectural boundaries, not
copied by them.

This module is that boundary: a thin, real re-export, not a reimplementation.
Anything that needs a model backend imports it from here going forward;
ml_workers/*.py keep importing model_backends directly (same-directory
import, no reason to add an indirection layer to already-working code) -
both paths resolve to the exact same classes.
"""
import sys
from pathlib import Path

_ML_WORKERS_DIR = Path(__file__).parent.parent / "ml_workers"
if str(_ML_WORKERS_DIR) not in sys.path:
    sys.path.insert(0, str(_ML_WORKERS_DIR))

from model_backends import (  # noqa: E402
    ModelBackend,
    GenerateResult,
    ModelBackendError,
    get_backend,
)
from model_backends.ollama_backend import OllamaBackend  # noqa: E402
from model_backends.openai_compatible_backend import OpenAICompatibleBackend  # noqa: E402

__all__ = [
    "ModelBackend",
    "GenerateResult",
    "ModelBackendError",
    "get_backend",
    "OllamaBackend",
    "OpenAICompatibleBackend",
]
