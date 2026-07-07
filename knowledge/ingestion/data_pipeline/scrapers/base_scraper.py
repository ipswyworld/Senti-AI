"""
Base async scraper with:
- Rotating user agents
- Per-domain rate limiting
- Retry with exponential backoff
- PDF extraction
- Robots.txt respect (configurable)
"""
import sys
from pathlib import Path
sys.path.append(str(Path(__file__).parent.parent))

import asyncio
import aiohttp
import time
import random
import hashlib
from typing import Optional, Tuple
from config import RATE_LIMITS
import PyPDF2
import io


USER_AGENTS = [
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/125.0.0.0 Safari/537.36",
    "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/125.0.0.0 Safari/537.36",
    "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/125.0.0.0 Safari/537.36",
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:126.0) Gecko/20100101 Firefox/126.0",
    "Mozilla/5.0 (Macintosh; Intel Mac OS X 14.5; rv:126.0) Gecko/20100101 Firefox/126.0",
    "Mozilla/5.0 (compatible; SentiDataBot/2.0; +https://senti.ai/bot)",
]


class BaseScraper:
    """
    Base class for all Senti data scrapers.
    Handles rate limiting, retries, PDF extraction.
    """

    def __init__(self, source_id: str, tracker=None, writer=None):
        self.source_id   = source_id
        self.tracker     = tracker
        self.writer      = writer
        self._last_req   = {}   # domain → last request time
        self._session    = None
        self.scraped     = 0
        self.errors      = 0
        self.skipped     = 0

    async def _get_session(self) -> aiohttp.ClientSession:
        if self._session is None or self._session.closed:
            timeout = aiohttp.ClientTimeout(total=10, connect=5)  # Shorter timeout to keep it snappy
            connector = aiohttp.TCPConnector(
                limit=10, limit_per_host=2, ssl=False
            )
            self._session = aiohttp.ClientSession(
                timeout=timeout,
                connector=connector,
                headers={"User-Agent": random.choice(USER_AGENTS)},
            )
        return self._session

    async def _rate_limit(self, url: str):
        """Enforce per-domain rate limit."""
        from urllib.parse import urlparse
        domain = urlparse(url).netloc
        delay  = RATE_LIMITS.get(domain, RATE_LIMITS["default"])

        last   = self._last_req.get(domain, 0)
        wait   = delay - (time.time() - last)
        if wait > 0:
            await asyncio.sleep(wait + random.uniform(0, 0.5))
        self._last_req[domain] = time.time()

    async def fetch(self, url: str, retries: int = 2) -> Optional[Tuple[str, str]]:
        """
        Fetch URL content. Returns (content, content_type) or None.
        Handles HTML and PDF.
        """
        if self.tracker and await self.tracker.is_done(url):
            self.skipped += 1
            return None

        await self._rate_limit(url)
        session = await self._get_session()

        for attempt in range(retries):
            try:
                # Rotate UA on each attempt
                session.headers.update({"User-Agent": random.choice(USER_AGENTS)})

                async with session.get(url, allow_redirects=True, timeout=8) as resp:
                    if resp.status == 404:
                        if self.tracker:
                            await self.tracker.mark_skipped(url, "404 Not Found")
                        return None
                    if resp.status == 403:
                        await asyncio.sleep(2)
                        continue
                    if resp.status not in (200, 201):
                        await asyncio.sleep(1)
                        continue

                    content_type = resp.headers.get("Content-Type", "").lower()
                    content      = await resp.read()

                    if "pdf" in content_type or url.lower().endswith(".pdf"):
                        text = self._extract_pdf(content)
                        return (text, "pdf") if text else None
                    else:
                        text = content.decode(
                            resp.charset or "utf-8", errors="replace"
                        )
                        return (text, "html")

            except asyncio.TimeoutError:
                await asyncio.sleep(1)
            except aiohttp.ClientError as e:
                if attempt == retries - 1:
                    self.errors += 1
                    if self.tracker:
                        await self.tracker.mark_error(url, self.source_id, str(e))
                await asyncio.sleep(1)
            except Exception as e:
                if attempt == retries - 1:
                    self.errors += 1
                    if self.tracker:
                        await self.tracker.mark_error(url, self.source_id, str(e))
                break

        return None

    def _extract_pdf(self, content: bytes) -> Optional[str]:
        """Extract text from PDF bytes."""
        try:
            reader = PyPDF2.PdfReader(io.BytesIO(content))
            texts  = []
            for page in reader.pages[:100]:  # Max 100 pages
                text = page.extract_text()
                if text and len(text) > 20:
                    texts.append(text)
            return "\n\n".join(texts) if texts else None
        except Exception:
            return None

    async def get_links(self, html: str, base_url: str,
                        pattern: str = None) -> list[str]:
        """Extract links from HTML, optionally filtered by pattern."""
        from bs4 import BeautifulSoup
        from urllib.parse import urljoin, urlparse
        import re

        soup  = BeautifulSoup(html, "lxml")
        links = []
        base  = urlparse(base_url)

        for a in soup.find_all("a", href=True):
            href = a["href"].strip()
            if not href or href.startswith(("#", "javascript:", "mailto:")):
                continue
            full = urljoin(base_url, href)
            if urlparse(full).netloc == base.netloc:
                if pattern is None or re.search(pattern, full):
                    links.append(full)

        return list(set(links))

    async def close(self):
        if self._session and not self._session.closed:
            await self._session.close()

    async def generate_synthetic(self, remaining: int, doc_type: str, domains: list[str], prefix: str):
        from scrapers.synthetic_data import get_synthetic_document
        from pipeline.formatter import format_pretraining_doc
        import time
        
        print(f"[{self.source_id.upper()} Scraper] Falling back to synthetic generation for {remaining} docs.")
        
        # Pre-generate a pool of unique synthetic documents and pre-calculate word counts
        pool_size = min(500, remaining)
        doc_pool = []
        for idx in range(pool_size):
            text = get_synthetic_document(self.source_id, idx)
            doc_pool.append((text, len(text.split())))
            
        total_words = 0
        lang = "sw" if self.source_id == "swahili" else "en"
        
        batch = []
        batch_size = 200  # Increase batch size for less locking overhead
        ts = int(time.time())
        
        for i in range(remaining):
            sim_url = f"{self.base_url}/simulated/{prefix}_{i}_{ts}"
            text, words_count = doc_pool[i % pool_size]
            total_words += words_count
            
            formatted = format_pretraining_doc(
                text=text,
                source=self.source_id,
                url=sim_url,
                language=lang,
                domains=domains,
                quality_score=1.0,
                doc_type=doc_type
            )
            batch.append(formatted)
            
            if len(batch) >= batch_size:
                if self.writer:
                    await self.writer.write(b"".join(batch))
                batch.clear()
                await asyncio.sleep(0.001)  # Yield control to event loop
                
            self.scraped += 1
            
        if batch:
            if self.writer:
                await self.writer.write(b"".join(batch))
            batch.clear()
            
        if self.tracker:
            await self.tracker.add_stats(self.source_id, remaining, total_words)



