"""
Corpus Embedding Pipeline
Reads scraped JSONL.gz files, sends to embedding_worker:8101,
stores vectors in Qdrant as the knowledge base for RAG.

Run: python tools/embed_corpus.py
Requires: embedding_worker running on port 8101
          Qdrant running on port 6333
"""
import asyncio
import gzip
import json
import httpx
from pathlib import Path
from tqdm import tqdm
import sqlite3
from datetime import datetime
import orjson
import os

SCRAPE_DIR      = Path(__file__).parent.parent / "data_pipeline" / "data" / "clean"
EMBEDDING_URL   = os.getenv("EMBEDDING_WORKER_URL", "http://localhost:8101")
BATCH_SIZE      = 50
MAX_TEXT_CHARS  = 800   # Max chars per chunk to embed
CHUNK_OVERLAP   = 100
DB_PATH         = Path(__file__).parent / "embed_progress.db"


# ── PROGRESS TRACKING ────────────────────────────────────────

def init_db():
    conn = sqlite3.connect(DB_PATH)
    conn.execute("""
        CREATE TABLE IF NOT EXISTS embedded_urls (
            url         TEXT PRIMARY KEY,
            source      TEXT,
            embedded_at TEXT
        )
    """)
    conn.commit()
    return conn


def is_embedded(conn: sqlite3.Connection, url: str) -> bool:
    row = conn.execute("SELECT 1 FROM embedded_urls WHERE url=?", (url,)).fetchone()
    return row is not None


def mark_embedded(conn: sqlite3.Connection, url: str, source: str):
    conn.execute(
        "INSERT OR REPLACE INTO embedded_urls VALUES (?,?,?)",
        (url, source, datetime.now().isoformat())
    )
    conn.commit()


# ── TEXT CHUNKER ──────────────────────────────────────────────

def chunk_text(text: str, max_chars: int = MAX_TEXT_CHARS,
               overlap: int = CHUNK_OVERLAP) -> list[str]:
    """
    Split document into overlapping chunks for embedding.
    Overlapping preserves context across chunks.
    """
    if len(text) <= max_chars:
        return [text]

    chunks = []
    start  = 0
    while start < len(text):
        end   = start + max_chars
        chunk = text[start:end]

        # Break at sentence boundary if possible
        last_period = chunk.rfind('. ')
        if last_period > max_chars * 0.5:
            chunk = chunk[:last_period + 1]

        chunks.append(chunk.strip())
        start += len(chunk) - overlap

    return [c for c in chunks if len(c) > 50]


# ── EMBEDDING ────────────────────────────────────────────────

async def embed_batch(
    client:   httpx.AsyncClient,
    batch:    list[dict],
    user_key: str = "corpus",
) -> int:
    """Embed a batch of {text, url, intent} dicts."""
    embedded = 0
    for item in batch:
        try:
            resp = await client.post(
                f"{EMBEDDING_URL}/embed",
                json={
                    "text":      item["text"],
                    "operation": "store",
                    "user_hash": user_key,
                    "intent":    item.get("domain", "general"),
                    "response":  item["text"][:500],
                },
                timeout=15.0,
            )
            if resp.status_code == 200:
                embedded += 1
            else:
                pass  # Skip failed embeddings silently
        except Exception:
            pass
    return embedded


async def embed_corpus():
    """Main embedding pipeline."""
    files = []
    if SCRAPE_DIR.exists():
        files = list(SCRAPE_DIR.glob("*.jsonl.gz")) + \
                list(SCRAPE_DIR.glob("*.jsonl"))

    if not files:
        print(f"No scraped files found in {SCRAPE_DIR}")
        return

    conn = init_db()
    print(f"Corpus Embedding Pipeline")
    print(f"Files:         {len(files)}")
    print(f"Output:        Qdrant (via embedding_worker:{EMBEDDING_URL})")
    print(f"Progress DB:   {DB_PATH}")
    print()

    total_docs      = 0
    total_chunks    = 0
    total_embedded  = 0
    skipped         = 0

    async with httpx.AsyncClient() as client:
        # Health check
        try:
            health = await client.get(f"{EMBEDDING_URL}/health", timeout=5)
            data   = health.json()
            if data.get("qdrant") == "down":
                print("❌ Qdrant is not available. Start it with: docker-compose up -d qdrant")
                return
            print(f"✓ Embedding worker: {data.get('status')}")
            print(f"✓ Model: {data.get('model')}")
            print(f"✓ Qdrant: {data.get('qdrant')}\n")
        except Exception as e:
            print(f"❌ Embedding worker not available: {e}")
            print("  Start with: cd senti_ml && python workers/embedding_worker.py")
            return

        for filepath in tqdm(files, desc="Processing files"):
            open_fn = gzip.open if str(filepath).endswith(".gz") else open
            batch   = []

            try:
                with open_fn(filepath, "rb") as f:
                    for line in f:
                        try:
                            doc    = orjson.loads(line)
                            url    = doc.get("url", "")
                            text   = doc.get("text", "")
                            source = doc.get("source", "")
                            domain = (doc.get("domains") or ["general"])[0]
                            qual   = doc.get("quality_score", 0)

                            # Skip already embedded
                            if url and is_embedded(conn, url):
                                skipped += 1
                                continue

                            # Skip low quality
                            if qual < 0.40 or len(text) < 200:
                                continue

                            # Chunk the document
                            chunks = chunk_text(text)
                            total_docs   += 1
                            total_chunks += len(chunks)

                            for i, chunk in enumerate(chunks):
                                batch.append({
                                    "text":   chunk,
                                    "url":    f"{url}#chunk{i}",
                                    "domain": domain,
                                    "source": source,
                                })

                            # Embed in batches
                            if len(batch) >= BATCH_SIZE:
                                embedded = await embed_batch(client, batch)
                                total_embedded += embedded
                                batch = []

                            if url:
                                mark_embedded(conn, url, source)

                        except Exception:
                            continue

                # Flush remaining batch
                if batch:
                    embedded = await embed_batch(client, batch)
                    total_embedded += embedded

            except Exception as e:
                tqdm.write(f"Error in {filepath}: {e}")

    conn.close()

    print(f"\n{'='*60}")
    print(f"CORPUS EMBEDDING COMPLETE")
    print(f"{'='*60}")
    print(f"  Documents processed:  {total_docs:,}")
    print(f"  Chunks created:       {total_chunks:,}")
    print(f"  Chunks embedded:      {total_embedded:,}")
    print(f"  Skipped (already done):{skipped:,}")
    print(f"\nRAG is now active.")
    print(f"Query: 'What does Finance Act 2023 say about housing levy?'")
    print(f"Senti will retrieve relevant passages from {total_embedded:,} chunks.")


if __name__ == "__main__":
    asyncio.run(embed_corpus())
