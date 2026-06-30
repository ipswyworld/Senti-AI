"""
Orchestrator for the Senti AI Ingestion Pipeline.
Coordinates concurrent scraping, pipeline filtering, and storage.
"""
import sys
from pathlib import Path
sys.path.append(str(Path(__file__).parent))

import argparse
import asyncio
from storage.tracker import Tracker
from storage.writer import RotatingWriter
from config import CLEAN_DIR, SUPER_DIR
from pipeline.deduplicator import Deduplicator
from monitor import print_dashboard

# Import specific scrapers
from scrapers.kenya_law import KenyaLawScraper
from scrapers.cbk import CBKScraper
from scrapers.kra import KRAScraper
from scrapers.treasury import TreasuryScraper
from scrapers.parliament import ParliamentScraper
from scrapers.nse import NSEScraper
from scrapers.sasra import SASRAScraper
from scrapers.cma import CMAScraper
from scrapers.ira import IRAScraper
from scrapers.knbs import KNBSSCraper
from scrapers.news import NewsScraper
from scrapers.swahili import SwahiliScraper
from scrapers.international import InternationalScraper

# Import superpack generator
from superpacks.domain_scrapers import run_generation_async


async def main():
    parser = argparse.ArgumentParser(description="Senti AI Data Ingestion Pipeline Orchestrator")
    parser.add_argument("--limit", type=int, default=500, help="Document limit per scraper (Stream 1)")
    parser.add_argument("--superpack-limit", type=int, default=500, help="Example limit per domain (Stream 2)")
    parser.add_argument("--simulate", action="store_true", help="Enable offline high-fidelity simulation")
    args = parser.parse_args()

    # 1. Initialize DB Tracker
    tracker = Tracker()
    await tracker.init()
    
    # 2. Initialize Shared Deduplicator
    deduplicator = Deduplicator()
    
    # 3. Initialize Shared Writers
    s1_writer = RotatingWriter("kenya_pack", CLEAN_DIR, max_bytes=50*1024*1024, compress=True)
    s2_writer = RotatingWriter("superpack", SUPER_DIR, max_bytes=50*1024*1024, compress=True)
    
    # 4. Instantiate Scrapers
    scrapers = {
        "kenya_law": KenyaLawScraper(tracker, s1_writer),
        "cbk": CBKScraper(tracker, s1_writer),
        "kra": KRAScraper(tracker, s1_writer),
        "treasury": TreasuryScraper(tracker, s1_writer),
        "parliament": ParliamentScraper(tracker, s1_writer),
        "nse": NSEScraper(tracker, s1_writer),
        "sasra": SASRAScraper(tracker, s1_writer),
        "cma": CMAScraper(tracker, s1_writer),
        "ira": IRAScraper(tracker, s1_writer),
        "knbs": KNBSSCraper(tracker, s1_writer),
        "news": NewsScraper(tracker, s1_writer),
        "swahili": SwahiliScraper(tracker, s1_writer),
        "international": InternationalScraper(tracker, s1_writer),
    }
    
    active_scrapers = set(scrapers.keys())
    
    # 5. Start Dashboard Monitor Task
    async def monitor_loop():
        while len(active_scrapers) > 0:
            await print_dashboard(tracker, deduplicator, active_scrapers)
            await asyncio.sleep(1.0)
        # Final print
        await print_dashboard(tracker, deduplicator, active_scrapers)
        
    monitor_task = asyncio.create_task(monitor_loop())
    
    # 6. Run Scrapers concurrently
    async def run_scraper_wrapper(name, scraper):
        try:
            await scraper.scrape(limit=args.limit, simulate=args.simulate)
        except Exception as e:
            print(f"Scraper {name} crashed: {e}")
        finally:
            active_scrapers.remove(name)
            await scraper.close()
            
    tasks = [
        asyncio.create_task(run_scraper_wrapper(name, scraper))
        for name, scraper in scrapers.items()
    ]
    
    # 7. Run Stream 2 (Superpack Classifier Data Generator) concurrently
    async def run_superpack_generator():
        try:
            active_scrapers.add("superpack_gen")
            await run_generation_async(s2_writer, limit_per_domain=args.superpack_limit)
        except Exception as e:
            print(f"Superpack generator crashed: {e}")
        finally:
            if "superpack_gen" in active_scrapers:
                active_scrapers.remove("superpack_gen")
                
    tasks.append(asyncio.create_task(run_superpack_generator()))
    
    # 8. Wait for all tasks to complete
    await asyncio.gather(*tasks)
    
    # 9. Clean up writers and monitor
    await s1_writer.close()
    await s2_writer.close()
    await monitor_task
    
    print("\n[Orchestrator] Data ingestion pipeline execution completed successfully!")


if __name__ == "__main__":
    asyncio.run(main())
