"""
LLM Worker — port 8100
Narration only. Receives pre-computed FEE results. Wraps them in natural
language. Never invents numbers.

Talks to whichever backend MODEL_BACKEND selects (model_backends/) —
Ollama by default, or any OpenAI-compatible server (vLLM, TGI, llama.cpp
server, LM Studio, ...) via MODEL_BACKEND=openai_compatible. See
model_backends/__init__.py for the env vars each backend reads.

Track 1 Phase 2.11: this worker used to hard-fail (500/502/504) on any
backend hiccup — a single timeout or transient HTTP error meant the whole
request failed, even when the caller already had a fully correct
pre-computed FEE result sitting right there in `req.fee_results` and only
needed a prose wrapper around it. Added: a bounded retry with exponential
backoff for transient errors, an in-process circuit breaker so a truly-down
backend fails fast instead of piling up 30s timeouts, and — the important
behavioral change — `/narrate` now returns 200 with a plain-text degraded
response whenever `fee_results` is present and the backend is unavailable,
instead of a 500/502/504. A user who already has the right VAT/PAYE/EMI/etc
number should never see an error just because the prose layer is down.
This resilience logic is backend-agnostic by design — it catches
ModelBackendError, not any one backend's specific exception types, so it
behaves identically regardless of which server is actually running behind
MODEL_BACKEND.
"""
import os
import time
import asyncio
import logging
from fastapi import FastAPI, HTTPException
from contracts import (LlmRequest, NarrationResponse, CompletionRequest, CompletionResponse,
                       FhpRenderRequest, FhpRenderResponse)
import fhp_bridge
import challenge_bridge
from dotenv import load_dotenv
from model_backends import get_backend, ModelBackendError, CircuitBreaker, CircuitBreakerConfig

load_dotenv()

SENTI_MODEL  = os.getenv("SENTI_MODEL", "senti-shujaa")
# Real fix: was hardcoded 30.0s, which is fine for GPU inference but far
# too short for CPU-only dev boxes (a 7B model with a several-hundred-token
# system prompt spends >30s just on prompt-eval, so every call hit all
# three retries and 502'd). Now env-configurable; leave at 30 for
# GPU/prod, raise (e.g. 180) via OLLAMA_TIMEOUT_SECS for CPU dev.
LLM_TIMEOUT  = float(os.getenv("OLLAMA_TIMEOUT_SECS", "30.0"))
backend      = get_backend()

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


# _CircuitBreaker used to be defined inline here (Track 1 Phase 2.11) -
# now lives in model_backends/resilience.py so intent_worker/rlm_worker/
# summary_worker share the exact same implementation instead of each
# needing its own copy (or, as was actually the case until Track 1
# [AI/LLM Infrastructure] #2, having none at all). Behavior unchanged.

_breaker = CircuitBreaker(CircuitBreakerConfig(CB_FAILURE_THRESHOLD, CB_COOLDOWN_S), name="llm_worker")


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


@app.get("/health")
async def health():
    backend_ok = await backend.health()
    return {
        "status":          "ok" if backend_ok else "degraded",
        "backend":         backend.name,
        "backend_up":      backend_ok,
        "model":           SENTI_MODEL,
        "circuit_breaker": _breaker.state,
    }


_background_challenges: set = set()   # shadow-mode tasks, kept referenced until they finish


async def _challenge_logged(query: str, fhp: dict, run_id: str):
    """Run R-5 and never raise: an agent-loop failure must not cost the user their answer."""
    try:
        return await challenge_bridge.run(query, fhp, backend, run_id)
    except Exception:
        logger.exception("agent challenge failed (run %s)", run_id)
        raise


async def _narrate_fhp(req: LlmRequest) -> NarrationResponse:
    """FHP narration with the R-5 Agent Challenge Loop around it (challenge_bridge.py, AGENT_CHALLENGE)."""
    fhp = req.fhp.model_dump() if hasattr(req.fhp, "model_dump") else req.fhp.dict()
    mode = challenge_bridge.mode()

    if mode == "off":
        return await _narrate_fhp_only(req)
    if not _breaker.allow_request():
        # The agents use the same backend; with the circuit open they would only time out.
        resp = await _narrate_fhp_only(req)
        resp.challenge = challenge_bridge.verdict(None, None, "skipped:circuit_open")
        return resp

    run_id = challenge_bridge.new_run_id()
    if mode == "shadow":
        resp = await _narrate_fhp_only(req)
        task = asyncio.ensure_future(_challenge_logged(req.query, fhp, run_id))
        _background_challenges.add(task)

        def _done(t):
            _background_challenges.discard(t)
            if not t.cancelled() and t.exception() is None and t.result() is not None:
                v = challenge_bridge.verdict(t.result(), run_id)
                logger.info("agent challenge (shadow) run %s: %s %s", run_id, v["status"], v["reasons"])
        task.add_done_callback(_done)
        resp.challenge = {"status": "shadow", "run_id": run_id, "reasons": [], "caveats": []}
        return resp

    # enforce: agents and narration run side by side; the slower of the two sets the latency.
    narrated, outcome = await asyncio.gather(_narrate_fhp_only(req), _challenge_logged(req.query, fhp, run_id),
                                             return_exceptions=True)
    if isinstance(narrated, BaseException):
        raise narrated
    if isinstance(outcome, BaseException):
        narrated.challenge = challenge_bridge.verdict(None, None, "error")
        return narrated
    v = challenge_bridge.verdict(outcome, run_id)
    narrated.challenge = v
    if v["status"] == "challenged":
        narrated.narration = challenge_bridge.refusal_text(outcome.result, fhp_bridge._lang(fhp))
        narrated.fhp_status = "refused:challenged"
        logger.warning("agent challenge refused run %s: %s", run_id, v["reasons"])
    return narrated


async def _narrate_fhp_only(req: LlmRequest) -> NarrationResponse:
    """Fact-Handle Protocol narration: the model sees handles, never values, and writes a template; the
    deterministic renderer fills the values. If the model is unavailable or its template is refused (it typed a
    number, cited no handle, ...), the fixed template is rendered instead, so the user still gets the figures and
    never a figure the model wrote."""
    fhp = req.fhp.model_dump() if hasattr(req.fhp, "model_dump") else req.fhp.dict()
    handles = fhp_bridge.build_handles(fhp)

    if not _breaker.allow_request():
        text, status = fhp_bridge.render_fixed(req.query, fhp, handles)
        return NarrationResponse(narration=text, model_version="fhp-fixed-template", tokens_used=0,
                                 fhp_status=f"fallback:circuit_open" if status == "rendered" else status)

    system, prompt = fhp_bridge.build_prompt_fhp(req.query, handles, fhp_bridge._lang(fhp), req.self_description)
    last_exc: Exception = None
    for attempt in range(MAX_RETRIES + 1):
        try:
            result = await backend.generate(prompt=prompt, system=system, max_tokens=req.max_tokens,
                                            temperature=0.1, stop=["[USER", "[CONTEXT", "[FACT HANDLES"],
                                            timeout_secs=LLM_TIMEOUT)
            _breaker.record_success()
            text, status = fhp_bridge.render_model_reply(req.query, fhp, handles, result.text.strip())
            return NarrationResponse(narration=text, model_version=result.model_version,
                                     tokens_used=result.tokens_used, fhp_status=status)
        except ModelBackendError as e:
            last_exc = e
            logger.warning("%s backend error on FHP narration (attempt %d/%d): %s", backend.name, attempt + 1,
                           MAX_RETRIES + 1, e)
        if attempt < MAX_RETRIES:
            await asyncio.sleep(RETRY_BASE_DELAY_S * (2 ** attempt))

    _breaker.record_failure()
    text, status = fhp_bridge.render_fixed(req.query, fhp, handles)
    return NarrationResponse(narration=text, model_version="fhp-fixed-template", tokens_used=0,
                             fhp_status="fallback:backend_unavailable" if status == "rendered" else status)


@app.post("/fhp/render", response_model=FhpRenderResponse)
async def fhp_render(req: FhpRenderRequest) -> FhpRenderResponse:
    """Render a FEE result's headline figures for a channel with the fixed template; no model involved. Used for
    SMS and USSD, where the text must fit the channel or be refused, never cut."""
    fhp = req.fhp.model_dump() if hasattr(req.fhp, "model_dump") else req.fhp.dict()
    text, status = fhp_bridge.render_fixed(req.query, fhp)
    return FhpRenderResponse(text=text, status=status)


@app.post("/narrate", response_model=NarrationResponse)
async def narrate(req: LlmRequest) -> NarrationResponse:
    if req.fhp is not None and fhp_bridge.enabled():
        return await _narrate_fhp(req)

    # Circuit open: fail fast rather than piling up 30s timeouts against a
    # bank we already know is down.
    if not _breaker.allow_request():
        if req.fee_results:
            return _degraded_narration(req, "circuit breaker open")
        raise HTTPException(status_code=503, detail="LLM narration temporarily unavailable (circuit open)")

    prompt = build_prompt(req)
    stop_sequences = ["[USER", "[CONTEXT", "[PRE-COMPUTED"]

    last_exc: Exception = None
    for attempt in range(MAX_RETRIES + 1):
        try:
            result = await backend.generate(
                prompt=prompt,
                system=SYSTEM_PROMPT,
                max_tokens=req.max_tokens,
                temperature=0.1,
                stop=stop_sequences,
                timeout_secs=LLM_TIMEOUT,
            )
            narration = result.text.strip()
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
                model_version=result.model_version,
                tokens_used=result.tokens_used,
            )

        except ModelBackendError as e:
            last_exc = e
            logger.warning("%s backend error (attempt %d/%d): %s", backend.name, attempt + 1, MAX_RETRIES + 1, e)

        if attempt < MAX_RETRIES:
            await asyncio.sleep(RETRY_BASE_DELAY_S * (2 ** attempt))

    # All retries exhausted — record the failure against the breaker and
    # decide whether we can degrade gracefully.
    _breaker.record_failure()

    if req.fee_results:
        return _degraded_narration(req, f"{backend.name} unreachable after {MAX_RETRIES + 1} attempts: {last_exc}")

    raise HTTPException(status_code=502, detail=f"{backend.name} backend error: {last_exc}")


@app.post("/complete", response_model=CompletionResponse)
async def complete(req: CompletionRequest) -> CompletionResponse:
    """
    Layer 10: generic completion for real agent execution — the 404 real
    agent definitions under agents/customer|team|platform/**/*.toml each
    carry their own real system prompt (resolved by
    agents/registry::PromptResolver — either a real hand-authored file,
    or a real deterministic synthesis from the agent's own
    purpose/responsibilities/skills, never a hardcoded persona). /narrate
    above is deliberately left untouched — this is a sibling endpoint,
    not a replacement, sharing the same real backend/retry/breaker
    infrastructure rather than duplicating it.
    """
    if not _breaker.allow_request():
        raise HTTPException(status_code=503, detail="LLM completion temporarily unavailable (circuit open)")

    last_exc: Exception = None
    for attempt in range(MAX_RETRIES + 1):
        try:
            result = await backend.generate(
                prompt=req.user_message,
                system=req.system_prompt,
                max_tokens=req.max_tokens,
                temperature=req.temperature,
                stop=[],
                timeout_secs=LLM_TIMEOUT,
            )
            text = result.text.strip()
            if not text:
                _breaker.record_failure()
                raise HTTPException(status_code=502, detail="Empty LLM response")

            _breaker.record_success()
            return CompletionResponse(
                text=text,
                model_version=result.model_version,
                tokens_used=result.tokens_used,
            )

        except ModelBackendError as e:
            last_exc = e
            logger.warning("%s backend error on /complete (attempt %d/%d): %s", backend.name, attempt + 1, MAX_RETRIES + 1, e)

        if attempt < MAX_RETRIES:
            await asyncio.sleep(RETRY_BASE_DELAY_S * (2 ** attempt))

    _breaker.record_failure()
    raise HTTPException(status_code=502, detail=f"{backend.name} backend error: {last_exc}")


if __name__ == "__main__":
    import uvicorn
    uvicorn.run(app, host="0.0.0.0", port=8100, log_level="info")
