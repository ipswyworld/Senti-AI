"""
RLM Worker — port 8102
Structured analysis drafts via LLM.
All output schema-validated before returning.
Rust treats this as hostile input until validated.

Talks to whichever backend MODEL_BACKEND selects (model_backends/) —
Ollama by default, or any OpenAI-compatible server via
MODEL_BACKEND=openai_compatible.
"""
import os
import json
import logging
from fastapi import FastAPI, HTTPException
from contracts import RlmRequest, AnalysisDraftResponse, VALID_DOMAINS
from dotenv import load_dotenv
from model_backends import get_backend, ModelBackendError, CircuitBreaker, CircuitBreakerConfig

load_dotenv()

SENTI_MODEL = os.getenv("SENTI_MODEL", "senti-shujaa")
RLM_TIMEOUT = 30.0
backend     = get_backend()

logger = logging.getLogger("rlm_worker")
logging.basicConfig(level=os.getenv("LOG_LEVEL", "info").upper())

app = FastAPI(title="Senti RLM Worker", version="2.0.0")

# Track 1 [AI/LLM Infrastructure] #2: this worker had NO circuit breaker
# or graceful fallback before this - confirmed by checking directly, not
# assumed - a down backend meant a hard 504 on every /analyze call.
_breaker = CircuitBreaker(CircuitBreakerConfig(failure_threshold=5, cooldown_s=30.0), name="rlm_worker")

RLM_SYSTEM = """You are a specialist analysis engine for Senti AI.
You produce structured analysis in strict JSON format.
You NEVER produce free-form text — only valid JSON.

Your output MUST be exactly this JSON structure, nothing else:
{
  "decision_draft": "<clear decision or recommendation>",
  "justification": "<specific reasoning with facts>",
  "confidence": <float 0.0 to 1.0>,
  "evidence": ["<fact 1>", "<fact 2>"]
}

Rules:
- confidence 0.9+ only when you have specific verified data
- confidence 0.5-0.7 for reasonable inference
- confidence below 0.5: say so in decision_draft
- Never hallucinate numbers you were not given
- If you cannot analyze: return confidence 0.3 and explain why"""


def build_rlm_prompt(req: RlmRequest) -> str:
    return (
        f"Domain: {req.domain}\n"
        f"Context: {req.context}\n\n"
        f"Query: {req.query}\n\n"
        f"Produce structured analysis JSON:"
    )


@app.get("/health")
async def health():
    backend_ok = await backend.health()
    return {
        "status": "ok" if backend_ok else "degraded", "backend": backend.name, "model": SENTI_MODEL,
        "circuit_breaker": _breaker.state,
    }


def _degraded_analysis(reason: str) -> AnalysisDraftResponse:
    """A confidence-0.0, explicitly-labeled degraded draft - RLM_SYSTEM's
    own prompt already tells the model "confidence below 0.5: say so in
    decision_draft," so a backend-unavailable response follows the exact
    same convention the Rust caller already knows to treat cautiously,
    rather than a distinct 504 error path it would need separate handling
    for."""
    logger.warning("Returning degraded analysis (%s)", reason)
    return AnalysisDraftResponse(
        decision_draft=f"Unable to analyze — reasoning backend unavailable ({reason}).",
        justification="The RLM backend could not be reached; no analysis was performed.",
        confidence=0.0,
        evidence=[],
        model_version="degraded-fallback",
    )


@app.post("/analyze", response_model=AnalysisDraftResponse)
async def analyze(req: RlmRequest) -> AnalysisDraftResponse:
    if req.domain not in VALID_DOMAINS:
        raise HTTPException(
            status_code=400,
            detail=f"Invalid domain '{req.domain}'. Valid: {sorted(VALID_DOMAINS)}"
        )

    # Circuit open: fail fast rather than piling up multi-second timeouts
    # against a backend we already know is down.
    if not _breaker.allow_request():
        return _degraded_analysis("circuit breaker open")

    try:
        result = await backend.generate(
            prompt=build_rlm_prompt(req),
            system=RLM_SYSTEM,
            max_tokens=300,
            temperature=0.05,   # very low — want structured output
            json_mode=True,
            timeout_secs=RLM_TIMEOUT,
        )
        raw_text = result.text.strip()

        # Parse JSON from response
        try:
            parsed = json.loads(raw_text)
        except json.JSONDecodeError:
            # Try to extract JSON from response
            import re
            match = re.search(r'\{.*\}', raw_text, re.DOTALL)
            if match:
                parsed = json.loads(match.group())
            else:
                raise HTTPException(
                    status_code=502,
                    detail=f"RLM worker returned non-JSON: {raw_text[:100]}"
                )

        # Schema-validate and clamp
        decision  = str(parsed.get("decision_draft", "")).strip()
        justif    = str(parsed.get("justification", "")).strip()
        confidence = float(parsed.get("confidence", 0.5))
        evidence   = [str(e) for e in parsed.get("evidence", []) if e]

        # Hard validation — Rust rejects if these fail
        if not decision:
            raise HTTPException(status_code=502, detail="Empty decision_draft from RLM")
        if not justif:
            raise HTTPException(status_code=502, detail="Empty justification from RLM")

        # Clamp confidence to valid range
        confidence = max(0.0, min(1.0, confidence))

        _breaker.record_success()
        return AnalysisDraftResponse(
            decision_draft=decision,
            justification=justif,
            confidence=confidence,
            evidence=evidence[:5],   # max 5 evidence items
            model_version=result.model_version,
        )

    except ModelBackendError as e:
        logger.warning("RLM %s backend error: %s", backend.name, e)
        _breaker.record_failure()
        return _degraded_analysis(f"backend error: {e}")
    except HTTPException:
        raise
    except Exception as e:
        logger.error("RLM error: %s", e)
        raise HTTPException(status_code=500, detail=str(e))


if __name__ == "__main__":
    import uvicorn
    uvicorn.run(app, host="0.0.0.0", port=8102, log_level="info")
