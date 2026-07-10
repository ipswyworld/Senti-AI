"""
Intent Worker — port 8103
Semantic intent proposal for ambiguous queries.
Rust gate accepts or rejects the proposal.
This worker only proposes — never decides.

Talks to whichever backend MODEL_BACKEND selects (model_backends/) —
Ollama by default, or any OpenAI-compatible server via
MODEL_BACKEND=openai_compatible.
"""
import os
import json
import logging
from fastapi import FastAPI, HTTPException
from contracts import IntentRequest, IntentProposalResponse, IntentAlternative, VALID_INTENTS
from dotenv import load_dotenv
from model_backends import get_backend, ModelBackendError, CircuitBreaker, CircuitBreakerConfig

load_dotenv()

SENTI_MODEL = os.getenv("SENTI_MODEL", "senti-shujaa")
TIMEOUT     = 10.0
backend     = get_backend()

logger = logging.getLogger("intent_worker")
logging.basicConfig(level=os.getenv("LOG_LEVEL", "info").upper())

app = FastAPI(title="Senti Intent Worker", version="2.0.0")

# Track 1 [AI/LLM Infrastructure] #2: this worker had NO circuit breaker
# before this - confirmed by checking directly, not assumed - meaning a
# down Ollama meant every single /classify call ate a fresh 10s timeout
# before hard-failing with a 504, instead of failing fast. Reuses the
# same breaker model_backends/resilience.py extracted from llm_worker.py.
_breaker = CircuitBreaker(CircuitBreakerConfig(failure_threshold=5, cooldown_s=30.0), name="intent_worker")

INTENT_SYSTEM = f"""You classify financial queries for Senti AI Kenya.
Return ONLY valid JSON with these exact intent codes:
{sorted(VALID_INTENTS)}

Output format (JSON only, no other text):
{{
  "intent": "<EXACT_INTENT_CODE>",
  "confidence": <0.0 to 1.0>,
  "alternatives": [
    {{"intent": "<CODE>", "confidence": <float>}}
  ]
}}

Rules:
- confidence 0.9+ for clear matches
- confidence 0.6-0.8 for probable matches
- confidence below 0.6: use GeneralQuery
- Only use intent codes from the list above
- No other JSON keys allowed"""


@app.get("/health")
async def health():
    backend_ok = await backend.health()
    return {
        "status": "ok" if backend_ok else "degraded", "backend": backend.name, "model": SENTI_MODEL,
        "circuit_breaker": _breaker.state,
    }


def _degraded_classification(reason: str) -> IntentProposalResponse:
    """GeneralQuery/low-confidence is already this worker's own established
    fallback shape for "couldn't reliably classify" (see the JSON-parse
    failure branch below) - a down backend gets the exact same honest
    signal rather than a distinct error path, and it composes naturally
    with brain/shujaa/orchestration/'s own confidence-threshold fallback
    to cognitive_core.think() (a low-confidence classification routes to
    reasoning either way, regardless of why the confidence is low)."""
    logger.warning("Returning degraded classification (%s)", reason)
    return IntentProposalResponse(proposed_intent="GeneralQuery", confidence=0.0, alternatives=[])


@app.post("/classify", response_model=IntentProposalResponse)
async def classify(req: IntentRequest) -> IntentProposalResponse:
    # Circuit open: fail fast rather than piling up multi-second timeouts
    # against a backend we already know is down.
    if not _breaker.allow_request():
        return _degraded_classification("circuit breaker open")

    prompt = (
        f"Context: {req.context_hint}\n"
        f"Query: {req.query}\n\n"
        "Classify this query (JSON only):"
    )

    try:
        result = await backend.generate(
            prompt=prompt,
            system=INTENT_SYSTEM,
            max_tokens=150,
            temperature=0.0,
            json_mode=True,
            timeout_secs=TIMEOUT,
        )
        raw = result.text.strip()

        parsed     = json.loads(raw)
        intent     = str(parsed.get("intent", "GeneralQuery"))
        confidence = float(parsed.get("confidence", 0.5))

        # Validate intent is in allowed set
        if intent not in VALID_INTENTS:
            intent     = "GeneralQuery"
            confidence = 0.3

        confidence = max(0.0, min(1.0, confidence))

        alternatives = []
        for alt in parsed.get("alternatives", [])[:3]:
            alt_intent = str(alt.get("intent", ""))
            alt_conf   = float(alt.get("confidence", 0.0))
            if alt_intent in VALID_INTENTS:
                alternatives.append(IntentAlternative(
                    intent=alt_intent,
                    confidence=max(0.0, min(1.0, alt_conf)),
                ))

        _breaker.record_success()
        return IntentProposalResponse(
            proposed_intent=intent,
            confidence=confidence,
            alternatives=alternatives,
        )

    except (json.JSONDecodeError, KeyError, ValueError):
        # Fallback to GeneralQuery on any parsing failure - not a backend
        # connectivity problem, so this doesn't count against the breaker.
        return IntentProposalResponse(
            proposed_intent="GeneralQuery",
            confidence=0.3,
            alternatives=[],
        )
    except ModelBackendError as e:
        logger.warning("Intent worker %s backend error: %s", backend.name, e)
        _breaker.record_failure()
        return _degraded_classification(f"backend error: {e}")
    except Exception as e:
        logger.error("Intent worker error: %s", e)
        raise HTTPException(status_code=500, detail=str(e))


if __name__ == "__main__":
    import uvicorn
    uvicorn.run(app, host="0.0.0.0", port=8103, log_level="info")
