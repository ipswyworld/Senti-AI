"""
configuration/ - per the brain/shujaa/ architecture: "Runtime
configuration, feature flags, model selection, thresholds, execution
policies, environment settings, and deployment-specific parameters."

Additive, not disruptive: every other module already reads its own env
vars directly at import time (narration.LLM_WORKER_URL,
memory_bridge.EMBEDDING_WORKER_URL, planning.CORE_API_URL, adapters'
MODEL_BACKEND via model_backends, etc.) - this module does NOT force them
to route through a shared object, which would mean touching 12 already-
tested modules for a purely organizational change. Instead, this is the
one place that reads ALL of those same env vars into a single validated
snapshot, for callers that want a startup healthcheck ("is everything
configured sanely before I start taking requests") or a single place to
see the full configuration surface, without hunting through 12 files.
"""
import os
from dataclasses import dataclass, field
from typing import Optional


@dataclass
class Config:
    # adapters/ (model_backends/)
    model_backend:          str = "ollama"
    ollama_url:              str = "http://localhost:11434"
    model_backend_url:        Optional[str] = None
    model_backend_api_key:     Optional[str] = None
    senti_model:                str = "senti-shujaa"
    # narration/
    llm_worker_url:              str = "http://localhost:8100"
    # memory_bridge/
    embedding_worker_url:         str = "http://localhost:8101"
    database_url:                  Optional[str] = None
    # planning/, world_model/, templates/ (core/api delegation)
    core_api_url:                    str = "http://localhost:8000"
    # tool_use/
    tool_use_host_mode:                str = "localhost"

    warnings: list[str] = field(default_factory=list)


def load() -> Config:
    """Reads the same env vars every other module already reads
    independently - this is a read-only aggregation, calling it doesn't
    change what any other module sees (they still read their own env vars
    directly, unaffected by whether load() was ever called)."""
    cfg = Config(
        model_backend=os.getenv("MODEL_BACKEND", "ollama").strip().lower(),
        ollama_url=os.getenv("OLLAMA_URL", "http://localhost:11434"),
        model_backend_url=os.getenv("MODEL_BACKEND_URL") or None,
        model_backend_api_key=os.getenv("MODEL_BACKEND_API_KEY") or None,
        senti_model=os.getenv("SENTI_MODEL", "senti-shujaa"),
        llm_worker_url=os.getenv("LLM_WORKER_URL", "http://localhost:8100"),
        embedding_worker_url=os.getenv("EMBEDDING_WORKER_URL", "http://localhost:8101"),
        database_url=os.getenv("DATABASE_URL") or None,
        core_api_url=os.getenv("CORE_API_URL", "http://localhost:8000"),
        tool_use_host_mode=os.getenv("TOOL_USE_HOST_MODE", "localhost"),
    )
    cfg.warnings = _validate(cfg)
    return cfg


def _validate(cfg: Config) -> list[str]:
    """Non-fatal - returns human-readable warnings rather than raising,
    since e.g. a missing DATABASE_URL only matters if a caller actually
    uses memory_bridge.personal_*, not universally. adapters/
    model_backends still raises its own hard RuntimeError for the
    MODEL_BACKEND=openai_compatible+no-URL case at actual call time - this
    is an earlier, softer warning for the same thing, for a startup check
    that wants to surface it before the first real request hits it."""
    warnings = []
    if cfg.model_backend not in ("ollama", "openai_compatible"):
        warnings.append(f"MODEL_BACKEND='{cfg.model_backend}' is not 'ollama' or 'openai_compatible' - adapters.get_backend() will raise at call time.")
    if cfg.model_backend == "openai_compatible" and not cfg.model_backend_url:
        warnings.append("MODEL_BACKEND=openai_compatible but MODEL_BACKEND_URL is not set - adapters.get_backend() will raise at call time.")
    if not cfg.database_url:
        warnings.append("DATABASE_URL is not set - memory_bridge.personal_remember()/personal_recall() will raise MemoryBridgeError if called.")
    return warnings
