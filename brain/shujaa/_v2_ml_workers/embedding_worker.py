"""
Embedding Worker — port 8101
sentence-transformers for embedding.
Qdrant for vector storage/retrieval.
"""
import os
import logging
from fastapi import FastAPI, HTTPException
from sentence_transformers import SentenceTransformer
from qdrant_client import QdrantClient
from qdrant_client.models import (
    VectorParams, Distance, PointStruct, Filter,
    FieldCondition, MatchValue,
)
from datetime import datetime, timezone
import uuid as uuid_lib
from contracts import (
    EmbeddingRequest, EmbeddingStoreResponse,
    EmbeddingSearchResponse, SemanticResult,
)
from dotenv import load_dotenv

load_dotenv()

QDRANT_URL       = os.getenv("QDRANT_URL", "http://localhost:6333")
EMBEDDING_MODEL  = os.getenv("EMBEDDING_MODEL", "all-MiniLM-L6-v2")
SCORE_THRESHOLD  = 0.60
VECTOR_DIM       = 384  # all-MiniLM-L6-v2 output dim

logger = logging.getLogger("embedding_worker")
logging.basicConfig(level=os.getenv("LOG_LEVEL", "info").upper())

app    = FastAPI(title="Senti Embedding Worker", version="2.0.0")
model  = None
qdrant = None


@app.on_event("startup")
async def startup():
    global model, qdrant
    logger.info("Loading embedding model: %s", EMBEDDING_MODEL)
    model = SentenceTransformer(EMBEDDING_MODEL)
    logger.info("Embedding model loaded")

    try:
        qdrant = QdrantClient(url=QDRANT_URL)
        logger.info("Qdrant connected: %s", QDRANT_URL)
    except Exception as e:
        logger.warning("Qdrant not available: %s — operating in stub mode", e)
        qdrant = None


def get_collection(user_hash: str) -> str:
    return f"memory_{user_hash[:8]}"


def ensure_collection(collection: str):
    if qdrant is None:
        return
    existing = [c.name for c in qdrant.get_collections().collections]
    if collection not in existing:
        qdrant.create_collection(
            collection_name=collection,
            vectors_config=VectorParams(
                size=VECTOR_DIM, distance=Distance.COSINE
            ),
        )


@app.get("/health")
async def health():
    qdrant_ok = qdrant is not None
    model_ok  = model is not None
    return {
        "status":  "ok" if (qdrant_ok and model_ok) else "degraded",
        "model":   "loaded" if model_ok  else "not loaded",
        "qdrant":  "up"     if qdrant_ok else "down",
    }


@app.post("/embed")
async def embed(req: EmbeddingRequest):
    if model is None:
        raise HTTPException(status_code=503, detail="Model not loaded")

    if req.operation == "store":
        return await _store(req)
    elif req.operation == "search":
        return await _search(req)
    else:
        raise HTTPException(status_code=400, detail="operation must be store or search")


async def _store(req: EmbeddingRequest) -> EmbeddingStoreResponse:
    if not req.response:
        raise HTTPException(status_code=400, detail="response required for store operation")

    if qdrant is None:
        logger.warning("Qdrant not available — skipping store")
        return EmbeddingStoreResponse(stored=False)

    try:
        collection = get_collection(req.user_hash)
        ensure_collection(collection)

        text_to_embed = f"{req.intent or ''}: {req.text[:100]}"
        vector        = model.encode(text_to_embed).tolist()
        point_id      = abs(hash(f"{req.user_hash}{req.text}{datetime.now()}")) % (2**31)

        qdrant.upsert(
            collection_name=collection,
            points=[PointStruct(
                id=point_id,
                vector=vector,
                payload={
                    "user_hash": req.user_hash,
                    "query":     req.text[:300],
                    "response":  req.response[:500],
                    "intent":    req.intent or "",
                    "timestamp": datetime.now(timezone.utc).isoformat(),
                },
            )],
        )
        return EmbeddingStoreResponse(stored=True)

    except Exception as e:
        logger.error("Store failed: %s", e)
        return EmbeddingStoreResponse(stored=False)


async def _search(req: EmbeddingRequest) -> EmbeddingSearchResponse:
    if qdrant is None:
        return EmbeddingSearchResponse(results=[])

    try:
        collection = get_collection(req.user_hash)
        existing   = [c.name for c in qdrant.get_collections().collections]
        if collection not in existing:
            return EmbeddingSearchResponse(results=[])

        vector  = model.encode(req.text[:100]).tolist()
        results = qdrant.search(
            collection_name=collection,
            query_vector=vector,
            limit=req.top_k,
            score_threshold=SCORE_THRESHOLD,
        )

        return EmbeddingSearchResponse(
            results=[
                SemanticResult(
                    query    =r.payload.get("query", ""),
                    response =r.payload.get("response", ""),
                    intent   =r.payload.get("intent", ""),
                    score    =round(r.score, 4),
                    timestamp=r.payload.get("timestamp", ""),
                )
                for r in results
            ]
        )

    except Exception as e:
        logger.error("Search failed: %s", e)
        return EmbeddingSearchResponse(results=[])


if __name__ == "__main__":
    import uvicorn
    uvicorn.run(app, host="0.0.0.0", port=8101, log_level="info")
