"""
LLM Worker — port 8100
Ollama client. Narration only.
Receives pre-computed FEE results.
Wraps them in natural language.
Never invents numbers.

Track 1 Phase 2.11: this worker used to hard-fail (500/502/504) on any
Ollama hiccup — a single timeout or transient HTTP error meant the whole
request failed, even when the caller already had a fully correct
pre-computed FEE result sitting right there in `req.fee_results` and only
needed a prose wrapper around it. Added: a bounded retry with exponential
backoff for transient errors, an in-process circuit breaker so a truly-down
Ollama fails fast instead of piling up 30s timeouts, and — the important
behavioral change — `/narrate` now returns 200 with a plain-text degraded
response whenever `fee_results` is present and the LLM path is unavailable,
instead of a 500/502/504. A user who already has the right VAT/PAYE/EMI/etc
number should never see an error just because the prose layer is down.
"""
import os
import time
import asyncio
import httpx
import logging
from fastapi import FastAPI, HTTPException
from contracts import LlmRequest, NarrationResponse
from dotenv import load_dotenv

load_dotenv()

OLLAMA_URL   = os.getenv("OLLAMA_URL", "http://localhost:11434")
SENTI_MODEL  = os.getenv("SENTI_MODEL", "senti-shujaa")
LLM_TIMEOUT  = 30.0

# ── Retry policy ────────────────────────────────────────────────
MAX_RETRIES        = 2          # total attempts = 1 + MAX_RETRIES
RETRY_BASE_DELAY_S = 0.5        # exponential backoff: 0.5s, 1.0s, ...

# ── Circuit breaker policy ──────────────────────────────────────
CB_FAILURE_THRESHOLD = 5        # consecutive failures before opening
CB_COOLDOWN_S        = 30.0     # how long the circuit stays open before a half-open probe

logger = logging.getLogger("llm_worker")
logging.basicConfig(level=os.getenv("LOG_LEVEL", "info").upper())

app = FastAPI(title="Senti LLM Worker", version="2.1.0")

SYSTEM_PROMPT = """You are Senti AI — finance intelligence for Kenya.

RULES YOU MUST FOLLOW:
1. NEVER calculate. All numbers come from the pre-computed results below.
2. NEVER invent amounts, rates, or figures.
3. If FEE results are provided, narrate them clearly. Do not add or change numbers.
4. Respond in the same language the user wrote in (English, Swahili, or Sheng).
5. If asked about tax evasion, fraud, bribery, or laundering: refuse clearly.
6. Distress signals: respond with empathy + Befrienders Kenya 0800 723 253.
7. Be concise. Answer the question. No filler text."""


class _CircuitBreaker:
    """
    Simple three-state breaker (closed / open / half-open), module-level
    (single-process worker — no shared state needed across processes).
    Not thread-safe against true concurrent mutation races, but FastAPI's
    default single-worker asyncio event loop means this is fine: no two
    coroutines mutate `_state` between an `await` boundary here.
    """
    def __init__(self, failure_threshold: int, cooldown_s: float):
        self.failure_threshold = failure_threshold
        self.cooldown_s        = cooldown_s
        self._consecutive_failures = 0
        self._state       = "closed"   # closed | open | half_open
        self._opened_at    = 0.0

    def allow_request(self) -> bool:
        if self._state == "open":
            if time.monotonic() - self._opened_at >= self.cooldown_s:
                self._state = "half_open"
                logger.info("Circuit breaker half-open — allowing one probe request")
                return True
            return False
        return True

    def record_success(self):
        if self._state != "closed":
            logger.info("Circuit breaker closed — Ollama recovered")
        self._consecutive_failures = 0
        self._state = "closed"

    def record_failure(self):
        self._consecutive_failures += 1
        if self._state == "half_open":
            # Probe failed — back to open, restart the cooldown.
            self._state = "open"
            self._opened_at = time.monotonic()
            logger.warning("Circuit breaker probe failed — reopening")
        elif self._consecutive_failures >= self.failure_threshold and self._state == "closed":
            self._state = "open"
            self._opened_at = time.monotonic()
            logger.warning(
                "Circuit breaker OPEN after %d consecutive Ollama failures — "
                "failing fast for %.0fs", self._consecutive_failures, self.cooldown_s,
            )

    @property
    def is_open(self) -> bool:
        return self._state == "open"


_breaker = _CircuitBreaker(CB_FAILURE_THRESHOLD, CB_COOLDOWN_S)


def build_prompt(req: LlmRequest) -> str:
    parts = []

    if req.self_description:
        parts.append(f"[CONTEXT]\n{req.self_description}")

    if req.fee_results:
        parts.append(
            f"[PRE-COMPUTED RESULTS — USE THESE EXACTLY]\n"
            f"{req.fee_results}\n"
            f"[END RESULTS — narrate these to the user, do not change any number]"
        )

    if req.context:
        parts.append(f"[MEMORY CONTEXT]\n{req.context}")

    parts.append(f"[USER QUERY]\n{req.query}")
    parts.append("[YOUR RESPONSE — narrate concisely in the user's language]")

    return "\n\n".join(parts)


def _degraded_narration(req: LlmRequest, reason: str) -> NarrationResponse:
    """
    Used when Ollama is unavailable/degraded but the caller already has a
    correct, pre-computed FEE result. Surfaces the numbers in plain text
    rather than failing the whole request — the numbers are already right,
    only the prose wrapper is missing.
    """
    text = (
        "I can't compose a natural-language explanation right now, but here "
        f"are the figures:\n\n{req.fee_results}"
    )
    logger.warning("Returning degraded narration (%s) with fee_results intact", reason)
    return NarrationResponse(narration=text, model_version="degraded-fallback", tokens_used=0)


async def _call_ollama_once(payload: dict) -> dict:
    async with httpx.AsyncClient(timeout=LLM_TIMEOUT) as client:
        r = await client.post(f"{OLLAMA_URL}/api/generate", json=payload)
        r.raise_for_status()
        return r.json()


@app.get("/health")
async def health():
    # Check if Ollama is reachable
    try:
        async with httpx.AsyncClient(timeout=3.0) as client:
            r = await client.get(f"{OLLAMA_URL}/api/tags")
            ollama_ok = r.status_code == 200
    except Exception:
        ollama_ok = False

    return {
        "status":          "ok" if ollama_ok else "degraded",
        "ollama":          "up" if ollama_ok else "down",
        "model":           SENTI_MODEL,
        "circuit_breaker": _breaker._state,
    }


@app.post("/narrate", response_model=NarrationResponse)
async def narrate(req: LlmRequest) -> NarrationResponse:
    # Circuit open: fail fast rather than piling up 30s timeouts against a
    # bank we already know is down.
    if not _breaker.allow_request():
        if req.fee_results:
            return _degraded_narration(req, "circuit breaker open")
        raise HTTPException(status_code=503, detail="LLM narration temporarily unavailable (circuit open)")

    prompt = build_prompt(req)
    payload = {
        "model":   SENTI_MODEL,
        "prompt":  prompt,
        "system":  SYSTEM_PROMPT,
        "stream":  False,
        "options": {
            "temperature":  0.1,
            "num_predict":  req.max_tokens,
            "stop":         ["[USER", "[CONTEXT", "[PRE-COMPUTED"],
        },
    }

    last_exc: Exception = None
    for attempt in range(MAX_RETRIES + 1):
        try:
            data = await _call_ollama_once(payload)
            narration = data.get("response", "").strip()
            if not narration:
                # Not a transient network error — retrying the identical
                # prompt is unlikely to help and burns the retry budget.
                # Treat as a failure for breaker purposes but don't retry.
                _breaker.record_failure()
                if req.fee_results:
                    return _degraded_narration(req, "empty LLM response")
                raise HTTPException(status_code=502, detail="Empty LLM response")

            _breaker.record_success()
            return NarrationResponse(
                narration=narration,
                model_version=SENTI_MODEL,
                tokens_used=data.get("eval_count", 0),
            )

        except httpx.TimeoutException as e:
            last_exc = e
            logger.warning("LLM timeout after %.1fs (attempt %d/%d)", LLM_TIMEOUT, attempt + 1, MAX_RETRIES + 1)
        except httpx.HTTPStatusError as e:
            last_exc = e
            logger.error("Ollama HTTP error (attempt %d/%d): %s", attempt + 1, MAX_RETRIES + 1, e)
        except httpx.HTTPError as e:
            last_exc = e
            logger.error("Ollama connection error (attempt %d/%d): %s", attempt + 1, MAX_RETRIES + 1, e)

        if attempt < MAX_RETRIES:
            await asyncio.sleep(RETRY_BASE_DELAY_S * (2 ** attempt))

    # All retries exhausted — record the failure against the breaker and
    # decide whether we can degrade gracefully.
    _breaker.record_failure()

    if req.fee_results:
        return _degraded_narration(req, f"Ollama unreachable after {MAX_RETRIES + 1} attempts: {last_exc}")

    if isinstance(last_exc, httpx.TimeoutException):
        raise HTTPException(status_code=504, detail=f"LLM timeout after {LLM_TIMEOUT}s (retried {MAX_RETRIES} times)")
    if isinstance(last_exc, httpx.HTTPStatusError):
        raise HTTPException(status_code=502, detail=f"Ollama error: {last_exc}")
    raise HTTPException(status_code=500, detail=str(last_exc) if last_exc else "Unknown LLM worker error")


if __name__ == "__main__":
    import uvicorn
    uvicorn.run(app, host="0.0.0.0", port=8100, log_level="info")
