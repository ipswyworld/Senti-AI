"""
Model backend interface - the one contract every serving backend implements.

Why this exists: llm_worker.py, intent_worker.py, rlm_worker.py, and
summary_worker.py all used to call Ollama's /api/generate directly, hardcoded
inline in each file. That meant "swap the model server" meant editing four
files identically. Every one of those workers now calls
`backend.generate(...)` instead, where `backend` is whichever
ModelBackend implementation MODEL_BACKEND selects at startup - Ollama today,
anything that speaks the OpenAI chat-completions API (vLLM, TGI, llama.cpp
server, LM Studio, a hosted OpenAI-compatible proxy, and - once real Shujaa
weights exist - Shujaa served through any of those) without touching the
worker files again.

Deliberately NOT responsible for retry/circuit-breaking - that stays in the
calling worker (see llm_worker.py's _CircuitBreaker), which already has
tested, working resilience logic that shouldn't move just because the
underlying transport became pluggable. A backend's generate() raises on
failure; the caller decides what to do about it.
"""
from abc import ABC, abstractmethod
from dataclasses import dataclass, field
from typing import Optional


@dataclass
class GenerateResult:
    text:           str
    model_version:  str
    tokens_used:    int = 0


class ModelBackendError(Exception):
    """Raised for any backend failure - network, timeout, non-2xx, malformed response.
    Callers catch this (not httpx-specific exceptions) so swapping backends
    never requires touching a worker's except clauses."""
    pass


class ModelBackend(ABC):
    """One text-generation call. Each concrete backend translates this
    generic shape into whatever wire format its server actually expects."""

    @abstractmethod
    async def generate(
        self,
        prompt:       str,
        system:       str = "",
        max_tokens:   int = 512,
        temperature:  float = 0.1,
        json_mode:    bool = False,
        stop:         Optional[list[str]] = None,
        timeout_secs: float = 30.0,
    ) -> GenerateResult:
        """Run one generation call. Raises ModelBackendError on any failure
        (network, timeout, non-2xx, response that can't be parsed into
        GenerateResult) - never returns a partial/malformed result."""
        raise NotImplementedError

    @abstractmethod
    async def health(self) -> bool:
        """True if the backend server is reachable and responding. Used by
        each worker's own /health endpoint - a worker is only "ok" if the
        backend behind it actually answers, not just because the FastAPI
        process itself is up."""
        raise NotImplementedError

    @property
    @abstractmethod
    def name(self) -> str:
        """Short identifier for logging/health responses, e.g. 'ollama' or
        'openai_compatible'."""
        raise NotImplementedError
