"""
Backend factory - the single place that decides which ModelBackend a worker
uses, based on the MODEL_BACKEND env var. Every worker that talks to an LLM
(llm_worker, intent_worker, rlm_worker, summary_worker) calls get_backend()
once at import time instead of hardcoding Ollama's URL inline.

Env vars:
  MODEL_BACKEND        "ollama" (default) | "openai_compatible" | "anthropic"
  SENTI_MODEL          model name/tag, default "senti-shujaa" - same var
                       every worker already read before this existed
  OLLAMA_URL           default "http://localhost:11434" (ollama backend only)
  MODEL_BACKEND_URL    base URL for the openai_compatible backend, e.g.
                       "http://localhost:8000/v1" for a local vLLM/TGI/
                       llama.cpp-server instance. Required when
                       MODEL_BACKEND=openai_compatible.
  MODEL_BACKEND_API_KEY  optional bearer token for the openai_compatible
                       backend (unused by default for local servers, needed
                       for hosted OpenAI-compatible APIs).
  MODEL_BACKEND=anthropic  hosted Claude (L-1, until a trained Senti model
                       exists). Credentials come from ANTHROPIC_API_KEY. Model
                       from ANTHROPIC_MODEL (default "claude-opus-5-5"; SENTI_MODEL
                       is a local model tag and is not used here), effort from
                       ANTHROPIC_EFFORT (default "medium"), refusal fallbacks
                       on unless ANTHROPIC_FALLBACKS=off.
"""
import os

from .base import ModelBackend, GenerateResult, ModelBackendError
from .ollama_backend import OllamaBackend
from .openai_compatible_backend import OpenAICompatibleBackend
from .anthropic_backend import AnthropicBackend
from .resilience import CircuitBreaker, CircuitBreakerConfig

__all__ = [
    "ModelBackend", "GenerateResult", "ModelBackendError", "get_backend",
    "CircuitBreaker", "CircuitBreakerConfig",
]


def get_backend() -> ModelBackend:
    kind  = os.getenv("MODEL_BACKEND", "ollama").strip().lower()
    model = os.getenv("SENTI_MODEL", "senti-shujaa")

    if kind == "ollama":
        return OllamaBackend(
            base_url=os.getenv("OLLAMA_URL", "http://localhost:11434"),
            model=model,
        )

    if kind == "openai_compatible":
        base_url = os.getenv("MODEL_BACKEND_URL", "")
        if not base_url:
            raise RuntimeError(
                "MODEL_BACKEND=openai_compatible requires MODEL_BACKEND_URL "
                "to be set (e.g. http://localhost:8000/v1 for a local vLLM/"
                "TGI/llama.cpp-server instance)."
            )
        return OpenAICompatibleBackend(
            base_url=base_url,
            model=model,
            api_key=os.getenv("MODEL_BACKEND_API_KEY", ""),
        )

    if kind == "anthropic":
        return AnthropicBackend(
            model=os.getenv("ANTHROPIC_MODEL", "claude-opus-5-5"),
            effort=os.getenv("ANTHROPIC_EFFORT", "medium"),
            fallbacks=os.getenv("ANTHROPIC_FALLBACKS", "on").strip().lower() != "off",
        )

    raise RuntimeError(
        f"Unknown MODEL_BACKEND '{kind}'. Valid values: 'ollama', 'openai_compatible', 'anthropic'."
    )
