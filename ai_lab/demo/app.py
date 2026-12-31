"""
The Senti demo page. No login, database, Docker or internet.

    python -m ai_lab.demo.app            then open http://localhost:8600

With a model served by Ollama or any OpenAI-compatible server, set SENTI_DEMO_MODEL=on and the MODEL_BACKEND variables
described in brain/shujaa/ml_workers/model_backends/__init__.py.
"""
from __future__ import annotations

import os
from datetime import date
from pathlib import Path

os.environ.setdefault("FHP_REPLAY_LOG", "off")   # keep what the audience types out of a log file

from fastapi import FastAPI  # noqa: E402
from fastapi.responses import FileResponse  # noqa: E402
from pydantic import BaseModel, Field  # noqa: E402

from ai_lab.demo import pipeline  # noqa: E402

app = FastAPI(title="Senti demo", docs_url=None, redoc_url=None)
backend = pipeline.model_from_env(os.environ)


class Ask(BaseModel):
    query: str = Field(min_length=1, max_length=500)
    on: date


@app.get("/")
async def page():
    return FileResponse(Path(__file__).parent / "index.html")


@app.get("/info")
async def info():
    return {"model": getattr(backend, "model", None), "today": date.today().isoformat()}


@app.post("/ask")
async def ask(body: Ask):
    return await pipeline.answer(body.query, body.on, backend, float(os.getenv("SENTI_DEMO_TIMEOUT", "60")))


if __name__ == "__main__":
    import uvicorn
    uvicorn.run(app, host="127.0.0.1", port=int(os.getenv("PORT", "8600")), log_level="warning")
