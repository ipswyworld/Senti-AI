"""
Inference Host — port 8200
Single process. All 19 superpack classifiers.
Routes by {domain} field. Loads models on demand.
Cache in RAM. Much lower RAM footprint than 16 processes.
"""
import os
import logging
from pathlib import Path
from fastapi import FastAPI, HTTPException
import sys

sys.path.insert(0, str(Path(__file__).parent.parent.parent / "workers"))
from contracts import SuperpackRequest, SuperpackResponse, VALID_DOMAINS
from base_classifier import load_model, score_query, DOMAIN_KEYWORDS

logger = logging.getLogger("inference_host")
logging.basicConfig(level=os.getenv("LOG_LEVEL", "info").upper())

# Weights live alongside each superpack directory
WEIGHTS_BASE = Path(__file__).parent.parent  # senti_ml/superpacks/

app    = FastAPI(title="Senti Superpack Inference Host", version="2.0.0")
_cache: dict = {}  # {domain: model | None}


def get_model(domain: str):
    if domain not in _cache:
        weights_dir = WEIGHTS_BASE / domain / "weights"
        weights_dir.mkdir(parents=True, exist_ok=True)
        model        = load_model(domain, weights_dir)
        _cache[domain] = model
        if model is None:
            logger.info("Domain %s: no weights found — using keyword fallback", domain)
        else:
            logger.info("Domain %s: model loaded", domain)
    return _cache[domain]


@app.get("/health")
async def health():
    loaded = [d for d, m in _cache.items() if m is not None]
    stub   = [d for d, m in _cache.items() if m is None]
    return {
        "status":          "ok",
        "domains_loaded":  loaded,
        "domains_fallback":stub,
        "total_domains":   len(VALID_DOMAINS),
    }


@app.post("/classify", response_model=SuperpackResponse)
async def classify(req: SuperpackRequest) -> SuperpackResponse:
    if req.domain not in VALID_DOMAINS:
        raise HTTPException(
            status_code=400,
            detail=f"Unknown domain: {req.domain}"
        )

    model              = get_model(req.domain)
    score, confidence  = score_query(req.query, req.domain, model)

    return SuperpackResponse(
        domain=req.domain,
        score=round(score, 4),
        confidence=round(confidence, 4),
    )


@app.on_event("startup")
async def preload_common():
    """Pre-load the most common domains at startup."""
    common = ["tax", "credit", "planning", "risk", "markets"]
    for domain in common:
        get_model(domain)
    logger.info("Pre-loaded %d common domain models", len(common))


if __name__ == "__main__":
    import uvicorn
    uvicorn.run(app, host="0.0.0.0", port=8200, log_level="info")
