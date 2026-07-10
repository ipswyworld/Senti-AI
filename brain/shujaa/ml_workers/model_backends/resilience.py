"""
model_backends/resilience.py

SENTI_TODO.md Track 1 [AI/LLM Infrastructure] #2: "Automatic fallback
handling when Ollama senti-shujaa is unreachable." llm_worker.py already
had a real, tested circuit breaker (Track 1 Phase 2.11) - but it was
defined inline in that one file, and base.py's own docstring explicitly
says this resilience logic "stays in the calling worker," which meant
intent_worker.py, rlm_worker.py, and summary_worker.py each independently
had NO circuit breaker at all: confirmed directly by grepping all three
before writing this, not assumed. Each would hammer a down Ollama with a
fresh multi-second timeout on every single request instead of failing
fast, and intent_worker/rlm_worker would raise a raw 504 rather than
degrading gracefully (summary_worker already had a graceful catch-all
fallback, just no fail-fast gate in front of it).

This module extracts the generic, backend-agnostic breaker (unchanged
behavior from llm_worker.py's original) so all four workers share one
real implementation instead of "the pattern exists in one file and the
other three just don't have it."
"""
import time
import logging
from dataclasses import dataclass

logger = logging.getLogger("shujaa.resilience")


@dataclass
class CircuitBreakerConfig:
    failure_threshold: int = 5      # consecutive failures before opening
    cooldown_s:         float = 30.0  # how long the circuit stays open before a half-open probe


class CircuitBreaker:
    """
    Simple three-state breaker (closed / open / half-open), module-level
    per worker process (single-process worker - no shared state needed
    across processes, matching the original llm_worker.py design exactly).
    Not thread-safe against true concurrent mutation races, but FastAPI's
    default single-worker asyncio event loop means this is fine: no two
    coroutines mutate `_state` between an `await` boundary here.
    """
    def __init__(self, config: CircuitBreakerConfig, name: str = "backend"):
        self.config = config
        self.name    = name
        self._consecutive_failures = 0
        self._state       = "closed"   # closed | open | half_open
        self._opened_at    = 0.0

    def allow_request(self) -> bool:
        if self._state == "open":
            if time.monotonic() - self._opened_at >= self.config.cooldown_s:
                self._state = "half_open"
                logger.info("[%s] circuit breaker half-open - allowing one probe request", self.name)
                return True
            return False
        return True

    def record_success(self):
        if self._state != "closed":
            logger.info("[%s] circuit breaker closed - backend recovered", self.name)
        self._consecutive_failures = 0
        self._state = "closed"

    def record_failure(self):
        self._consecutive_failures += 1
        if self._state == "half_open":
            # Probe failed - back to open, restart the cooldown.
            self._state = "open"
            self._opened_at = time.monotonic()
            logger.warning("[%s] circuit breaker probe failed - reopening", self.name)
        elif self._consecutive_failures >= self.config.failure_threshold and self._state == "closed":
            self._state = "open"
            self._opened_at = time.monotonic()
            logger.warning(
                "[%s] circuit breaker OPEN after %d consecutive failures - "
                "failing fast for %.0fs", self.name, self._consecutive_failures, self.config.cooldown_s,
            )

    @property
    def is_open(self) -> bool:
        return self._state == "open"

    @property
    def state(self) -> str:
        return self._state
