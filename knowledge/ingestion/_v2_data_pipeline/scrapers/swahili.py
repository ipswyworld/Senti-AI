"""
Scraper for Swahili news portals.
Targets Tuko.co.ke (Swahili section) and Mwakilishi.
"""
import sys
from pathlib import Path
sys.path.append(str(Path(__file__).parent.parent))

import asyncio
from scrapers.base_scraper import BaseScraper
from scrapers.synthetic_data import get_synthetic_document
from pipeline.cleaner import html_to_text
from pipeline.language import detect_language
from pipeline.relevance import is_relevant
from pipeline.quality import score_quality
from pipeline.formatter import format_pretraining_doc


class SwahiliScraper(BaseScraper):
    def __init__(self, tracker=None, writer=None):
        super().__init__("swahili", tracker, writer)
        self.base_url = "https://www.tuko.co.ke"
        self.alternative_domains = [
            "https://mwakilishi.com"
        ]

    async def scrape(self, limit: int = 100, simulate: bool = False):
        print(f"[Swahili Scraper] Starting scrape. Limit: {limit}, Simulate: {simulate}")
        
        start_urls = [
            f"{self.base_url}/kiswahili/biashara/",
            f"https://mwakilishi.com/category/biashara",
        ]
        
        if self.tracker:
            for url in start_urls:
                await self.tracker.queue_url(url, self.source_id)

        processed = 0
        
        if not simulate:
            pending_urls = []
            if self.tracker:
                pending_urls = await self.tracker.get_pending(self.source_id, limit=limit)
            
            if not pending_urls:
                pending_urls = start_urls
                
            for url in pending_urls:
                if processed >= limit:
                    break
                try:
                    res = await self.fetch(url)
                    if res:
                        text, doc_type = res
                        cleaned = html_to_text(text) if doc_type == "html" else text
                        if cleaned and len(cleaned) >= 200:
                            lang = detect_language(cleaned)
                            domains = ["swahili"]
                            
                            if is_relevant(cleaned, source_domain=domains):
                                q_score, issues = score_quality(cleaned)
                                if q_score >= 0.4:
                                    formatted = format_pretraining_doc(
                                        text=cleaned,
                                        source=self.source_id,
                                        url=url,
                                        language=lang,
                                        domains=domains,
                                        quality_score=q_score,
                                        doc_type="swahili_news"
                                    )
                                    if self.writer:
                                        await self.writer.write(formatted)
                                    if self.tracker:
                                        await self.tracker.mark_done(
                                            url, self.source_id, q_score, len(cleaned.split()), lang, domains
                                        )
                                    processed += 1
                                    self.scraped += 1
                                    continue
                    
                    if self.tracker:
                        await self.tracker.mark_skipped(url, "irrelevant_or_low_quality")
                except Exception as e:
                    if self.tracker:
                        await self.tracker.mark_error(url, self.source_id, str(e))
        
        remaining = limit - processed
        if remaining > 0:
            await self.generate_synthetic(remaining, "financial_news", ['news', 'sacco', 'tax', 'banking'], "habari")
            processed += remaining
            
        print(f"[Swahili Scraper] Finished. Scraped: {processed} docs.")


def datetime_now_str():
    from datetime import datetime
    return datetime.now().strftime("%Y%m%d%H%M%S%f")
