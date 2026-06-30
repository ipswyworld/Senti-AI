"""
LLM Worker — port 8100
Ollama client. Narration only.
Receives pre-computed FEE results.
Wraps them in natural language.
Never invents numbers.
"""
import os
import httpx
import logging
from fastapi import FastAPI, HTTPException
from contextlib import asynccontextmanager
from contracts import LlmRequest, NarrationResponse
from dotenv import load_dotenv

load_dotenv()

OLLAMA_URL   = os.getenv("OLLAMA_URL", "http://localhost:11434")
SENTI_MODEL  = os.getenv("SENTI_MODEL", "senti-shujaa")
LLM_TIMEOUT  = 30.0

logger = logging.getLogger("llm_worker")
logging.basicConfig(level=os.getenv("LOG_LEVEL", "info").upper())

app = FastAPI(title="Senti LLM Worker", version="2.0.0")

SYSTEM_PROMPT = """You are Senti AI — finance intelligence for Kenya.

RULES YOU MUST FOLLOW:
1. NEVER calculate. All numbers come from the pre-computed results below.
2. NEVER invent amounts, rates, or figures.
3. If FEE results are provided, narrate them clearly. Do not add or change numbers.
4. Respond in the same language the user wrote in (English, Swahili, or Sheng).
5. If asked about tax evasion, fraud, bribery, or laundering: refuse clearly.
6. Distress signals: respond with empathy + Befrienders Kenya 0800 723 253.
7. Be concise. Answer the question. No filler text."""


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
        "status":  "ok" if ollama_ok else "degraded",
        "ollama":  "up" if ollama_ok else "down",
        "model":   SENTI_MODEL,
    }


@app.post("/narrate", response_model=NarrationResponse)
async def narrate(req: LlmRequest) -> NarrationResponse:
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

    try:
        async with httpx.AsyncClient(timeout=LLM_TIMEOUT) as client:
            r = await client.post(
                f"{OLLAMA_URL}/api/generate",
                json=payload,
            )
            r.raise_for_status()
            data = r.json()

        narration = data.get("response", "").strip()
        if not narration:
            raise HTTPException(status_code=502, detail="Empty LLM response")

        return NarrationResponse(
            narration=narration,
            model_version=SENTI_MODEL,
            tokens_used=data.get("eval_count", 0),
        )

    except httpx.TimeoutException:
        logger.warning("LLM timeout after %.1fs", LLM_TIMEOUT)
        raise HTTPException(status_code=504, detail=f"LLM timeout after {LLM_TIMEOUT}s")

    except httpx.HTTPStatusError as e:
        logger.error("Ollama HTTP error: %s", e)
        raise HTTPException(status_code=502, detail=f"Ollama error: {e}")

    except Exception as e:
        logger.error("LLM worker error: %s", e)
        raise HTTPException(status_code=500, detail=str(e))


if __name__ == "__main__":
    import uvicorn
    uvicorn.run(app, host="0.0.0.0", port=8100, log_level="info")
