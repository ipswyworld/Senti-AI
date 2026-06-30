"""
Intent Worker — port 8103
Semantic intent proposal for ambiguous queries.
Rust gate accepts or rejects the proposal.
This worker only proposes — never decides.
"""
import os
import httpx
import json
import logging
from fastapi import FastAPI, HTTPException
from contracts import IntentRequest, IntentProposalResponse, IntentAlternative, VALID_INTENTS
from dotenv import load_dotenv

load_dotenv()

OLLAMA_URL  = os.getenv("OLLAMA_URL", "http://localhost:11434")
SENTI_MODEL = os.getenv("SENTI_MODEL", "senti-shujaa")
TIMEOUT     = 10.0

logger = logging.getLogger("intent_worker")
logging.basicConfig(level=os.getenv("LOG_LEVEL", "info").upper())

app = FastAPI(title="Senti Intent Worker", version="2.0.0")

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
    return {"status": "ok", "model": SENTI_MODEL}


@app.post("/classify", response_model=IntentProposalResponse)
async def classify(req: IntentRequest) -> IntentProposalResponse:
    prompt = (
        f"Context: {req.context_hint}\n"
        f"Query: {req.query}\n\n"
        "Classify this query (JSON only):"
    )

    payload = {
        "model":   SENTI_MODEL,
        "prompt":  prompt,
        "system":  INTENT_SYSTEM,
        "stream":  False,
        "format":  "json",
        "options": {"temperature": 0.0, "num_predict": 150},
    }

    try:
        async with httpx.AsyncClient(timeout=TIMEOUT) as client:
            r = await client.post(f"{OLLAMA_URL}/api/generate", json=payload)
            r.raise_for_status()
            raw = r.json().get("response", "").strip()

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

        return IntentProposalResponse(
            proposed_intent=intent,
            confidence=confidence,
            alternatives=alternatives,
        )

    except (json.JSONDecodeError, KeyError, ValueError):
        # Fallback to GeneralQuery on any parsing failure
        return IntentProposalResponse(
            proposed_intent="GeneralQuery",
            confidence=0.3,
            alternatives=[],
        )
    except httpx.TimeoutException:
        raise HTTPException(status_code=504, detail="Intent worker timeout")
    except Exception as e:
        logger.error("Intent worker error: %s", e)
        raise HTTPException(status_code=500, detail=str(e))


if __name__ == "__main__":
    import uvicorn
    uvicorn.run(app, host="0.0.0.0", port=8103, log_level="info")
