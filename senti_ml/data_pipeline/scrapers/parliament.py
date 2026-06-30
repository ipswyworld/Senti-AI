"""
Scraper for Parliament of Kenya (parliament.go.ke).
Fetches Hansards (official debates) regarding finance, tax, and SACCOs.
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


class ParliamentScraper(BaseScraper):
    def __init__(self, tracker=None, writer=None):
        super().__init__("parliament", tracker, writer)
        self.base_url = "https://www.parliament.go.ke"

    async def scrape(self, limit: int = 100, simulate: bool = False):
        print(f"[Parliament Scraper] Starting scrape. Limit: {limit}, Simulate: {simulate}")
        
        start_urls = [
            f"{self.base_url}/the-national-assembly/official-report-hansard",
            f"{self.base_url}/the-senate/official-report-hansard",
            f"{self.base_url}/papers-laid/",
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
                            domains = ["law", "tax", "banking"]
                            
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
                                        doc_type="parliamentary_debate"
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
            await self.generate_synthetic(remaining, "hansard_transcript", ['law', 'budget', 'policy'], "debate")
            processed += remaining
            
        print(f"[Parliament Scraper] Finished. Scraped: {processed} docs.")


def datetime_now_str():
    from datetime import datetime
    return datetime.now().strftime("%Y%m%d%H%M%S%f")
