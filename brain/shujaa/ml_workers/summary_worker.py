"""
Summary Worker — port 8104
Thread context compression.
Called when thread reaches 20 messages or 10k tokens.

Talks to whichever backend MODEL_BACKEND selects (model_backends/) —
Ollama by default, or any OpenAI-compatible server via
MODEL_BACKEND=openai_compatible.
"""
import os
import json
import logging
from fastapi import FastAPI, HTTPException
from contracts import SummaryRequest, SummaryResponse
from dotenv import load_dotenv
from model_backends import get_backend, ModelBackendError

load_dotenv()

SENTI_MODEL = os.getenv("SENTI_MODEL", "senti-shujaa")
TIMEOUT     = 15.0
backend     = get_backend()

logger = logging.getLogger("summary_worker")
logging.basicConfig(level=os.getenv("LOG_LEVEL", "info").upper())

app = FastAPI(title="Senti Summary Worker", version="2.0.0")

SUMMARY_SYSTEM = """You compress financial conversation history for Senti AI.
Return ONLY valid JSON:
{
  "updated_summary": "<2-3 sentence summary of key facts and decisions>",
  "key_facts": ["<fact 1>", "<fact 2>", "<fact 3>"]
}

Focus on:
- Income, expenses, financial goals
- Decisions made (loans, investments, tax filings)
- Active tasks or pending actions
- User's language preference
Omit: pleasantries, repeated questions, system messages."""


@app.get("/health")
async def health():
    backend_ok = await backend.health()
    return {"status": "ok" if backend_ok else "degraded", "backend": backend.name}


@app.post("/compress", response_model=SummaryResponse)
async def compress(req: SummaryRequest) -> SummaryResponse:
    if not req.messages:
        return SummaryResponse(
            updated_summary=req.current_summary,
            key_facts=[],
        )

    messages_text = "\n".join(req.messages[-20:])  # last 20 messages
    prompt = (
        f"Previous summary: {req.current_summary}\n\n"
        f"Recent messages:\n{messages_text}\n\n"
        "Produce updated summary JSON:"
    )

    try:
        result = await backend.generate(
            prompt=prompt,
            system=SUMMARY_SYSTEM,
            max_tokens=300,
            temperature=0.1,
            json_mode=True,
            timeout_secs=TIMEOUT,
        )
        parsed = json.loads(result.text or "{}")

        summary   = str(parsed.get("updated_summary", req.current_summary)).strip()
        key_facts = [str(f) for f in parsed.get("key_facts", [])[:5] if f]

        return SummaryResponse(
            updated_summary=summary or req.current_summary,
            key_facts=key_facts,
        )

    except Exception as e:
        logger.warning("Summary compression failed: %s — returning existing", e)
        return SummaryResponse(
            updated_summary=req.current_summary,
            key_facts=[],
        )


if __name__ == "__main__":
    import uvicorn
    uvicorn.run(app, host="0.0.0.0", port=8104, log_level="info")
