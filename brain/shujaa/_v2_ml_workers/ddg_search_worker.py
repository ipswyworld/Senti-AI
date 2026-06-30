"""
DuckDuckGo Web Search Worker — port 8312
Fetches search results without API keys.
Features:
  - Cache results in Redis (< 6 hours old)
  - Scrapes ddg HTML interface (un-authenticated)
  - Fallback to DuckDuckGo Instant Answer API
  - Kafka query auditing (senti.search.events)
"""
import asyncio
import os
import json
import uuid
import httpx
import re
from datetime import datetime, timezone
from typing import Optional, List, Dict
from fastapi import FastAPI, HTTPException
from pydantic import BaseModel
from dotenv import load_dotenv
import redis.asyncio as aioredis
import logging

load_dotenv()

REDIS_URL            = os.getenv("REDIS_URL", "redis://:senti_redis_dev@localhost:6379")
KAFKA_BROKERS        = os.getenv("KAFKA_BROKERS", "localhost:9092")
SEARCH_TTL_SECS      = 21600   # 6 hours cache

logger = logging.getLogger("search_worker")
logging.basicConfig(level=os.getenv("LOG_LEVEL", "INFO").upper())

app = FastAPI(title="Senti DuckDuckGo Search Worker", version="2.0.0")

class SearchRequest(BaseModel):
    query:        str
    request_id:   Optional[str] = None
    user_hash:    Optional[str] = None
    triggered_by: Optional[str] = "system"  # "user" | "system" | "rates"

class SearchResultItem(BaseModel):
    title:   str
    url:     str
    snippet: str

class SearchResponse(BaseModel):
    query:      str
    results:    List[SearchResultItem]
    source:     str
    latency_ms: u64 if hasattr(__import__('pydantic'), 'u64') else int

# ── REDIS CLIENT ─────────────────────────────────────────────

_redis_client = None

async def get_redis():
    global _redis_client
    if _redis_client is None:
        _redis_client = aioredis.from_url(REDIS_URL, decode_responses=True)
    return _redis_client

# ── SEARCH IMPLEMENTATION ─────────────────────────────────────

async def scrape_ddg_html(query: str) -> List[Dict[str, str]]:
    """Scrapes html.duckduckgo.com/html/ using regex."""
    try:
        async with httpx.AsyncClient(timeout=10) as client:
            headers = {
                "User-Agent": "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36",
                "Accept-Language": "en-US,en;q=0.9",
            }
            # DuckDuckGo HTML search expects a POST or GET with q
            resp = await client.post(
                "https://html.duckduckgo.com/html/",
                data={"q": query},
                headers=headers
            )
            if resp.status_code != 200:
                logger.warning(f"DDG HTML search returned status {resp.status_code}")
                return []
            
            html = resp.text
            
            # Simple regex parser for ddg html results
            # Results are contained inside <div class="result__body"> ... </div>
            results = []
            bodies = re.findall(r'<div class="result__body">.*?</div>\s*</div>', html, re.DOTALL)
            
            for body in bodies:
                # Extract URL and Title
                url_title_match = re.search(
                    r'<a class="result__url"[^>]*href="([^"]+)"[^>]*>(.*?)</a>', 
                    body, re.DOTALL
                )
                if not url_title_match:
                    # Alternative class structure
                    url_title_match = re.search(
                        r'<a class="result__snippet"[^>]*href="([^"]+)"[^>]*>(.*?)</a>', 
                        body, re.DOTALL
                    )
                
                # Extract Snippet
                snippet_match = re.search(
                    r'<a class="result__snippet"[^>]*>(.*?)</a>', 
                    body, re.DOTALL
                )
                if not snippet_match:
                    snippet_match = re.search(
                        r'<td class="result-snippet"[^>]*>(.*?)</td>',
                        body, re.DOTALL
                    )
                
                if url_title_match:
                    raw_url = url_title_match.group(1)
                    # Resolve ddg proxy links if any (e.g. //duckduckgo.com/y.js?ad_provider...)
                    if "duckduckgo.com/y.js" in raw_url:
                        continue
                        
                    raw_title = url_title_match.group(2)
                    # Clean html tags
                    title = re.sub(r'<[^>]+>', '', raw_title).strip()
                    
                    raw_snippet = snippet_match.group(1) if snippet_match else ""
                    snippet = re.sub(r'<[^>]+>', '', raw_snippet).strip()
                    
                    # Clean up spaces/newlines
                    title = " ".join(title.split())
                    snippet = " ".join(snippet.split())
                    
                    results.append({
                        "title": title,
                        "url": raw_url,
                        "snippet": snippet
                    })
                    
            return results[:10]  # Limit to top 10 results
            
    except Exception as e:
        logger.error(f"DDG HTML scrape failed: {e}")
        return []

async def fetch_ddg_api(query: str) -> List[Dict[str, str]]:
    """Instant Answer API fallback."""
    try:
        async with httpx.AsyncClient(timeout=8) as client:
            resp = await client.get(
                "https://api.duckduckgo.com/",
                params={
                    "q": query,
                    "format": "json",
                    "no_html": "1",
                    "skip_disambig": "1"
                }
            )
            if resp.status_code != 200:
                return []
                
            data = resp.json()
            results = []
            
            # 1. Main abstract
            abstract = data.get("AbstractText", "")
            abstract_url = data.get("AbstractURL", "")
            if abstract and abstract_url:
                results.append({
                    "title": data.get("Heading", "Abstract Answer"),
                    "url": abstract_url,
                    "snippet": abstract
                })
                
            # 2. Related topics
            for topic in data.get("RelatedTopics", [])[:5]:
                if "Text" in topic and "FirstURL" in topic:
                    text = topic["Text"]
                    # Extract title/snippet from text
                    parts = text.split(" - ", 1)
                    title = parts[0] if len(parts) > 1 else "Related Answer"
                    snippet = parts[1] if len(parts) > 1 else text
                    results.append({
                        "title": title,
                        "url": topic["FirstURL"],
                        "snippet": snippet
                    })
                    
            return results
    except Exception as e:
        logger.error(f"DDG API fetch failed: {e}")
        return []

# ── API ENDPOINTS ─────────────────────────────────────────────

@app.get("/health")
async def health():
    redis = await get_redis()
    redis_ok = await redis.ping()
    return {
        "status": "ok",
        "redis": "up" if redis_ok else "down"
    }

@app.post("/search")
async def search(req: SearchRequest):
    start_time = datetime.now()
    redis = await get_redis()
    
    cache_key = f"senti:search:cache:{req.query.strip().lower()}"
    cached = await redis.get(cache_key)
    
    if cached:
        results = json.loads(cached)
        source = "cache"
    else:
        # Perform HTML search
        results = await scrape_ddg_html(req.query)
        source = "ddg_html"
        
        # Fallback to API if HTML scrape failed
        if not results:
            results = await fetch_ddg_api(req.query)
            source = "ddg_api"
            
        if results:
            # Cache results
            await redis.setex(cache_key, SEARCH_TTL_SECS, json.dumps(results))
            
    latency_ms = int((datetime.now() - start_time).total_seconds() * 1000)
    
    # Publish Kafka event (fire-and-forget)
    try:
        from confluent_kafka import Producer
        p = Producer({"bootstrap.servers": KAFKA_BROKERS})
        event = {
            "event_id":      str(uuid.uuid4()),
            "timestamp":     datetime.now(timezone.utc).isoformat(),
            "request_id":    req.request_id or str(uuid.uuid4()),
            "user_hash":     req.user_hash or "anonymous",
            "query":         req.query,
            "results_count": len(results),
            "latency_ms":    latency_ms,
            "triggered_by":  req.triggered_by
        }
        p.produce("senti.search.events", json.dumps(event).encode())
        p.flush(timeout=2)
    except Exception as e:
        logger.warning(f"Kafka search audit event failed: {e}")
        
    return {
        "query": req.query,
        "results": results,
        "source": source,
        "latency_ms": latency_ms
    }

if __name__ == "__main__":
    import uvicorn
    uvicorn.run("ddg_search_worker:app", host="0.0.0.0", port=8312, reload=True)
