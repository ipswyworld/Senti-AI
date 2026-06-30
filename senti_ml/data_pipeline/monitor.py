"""
Terminal progress dashboard for Senti AI data pipeline.
Displays live crawl stats, deduplication rates, and storage volumes.
"""
import sys
from pathlib import Path
sys.path.append(str(Path(__file__).parent))

import os
from rich.console import Console
from rich.table import Table
from rich.panel import Panel
from rich.progress import Progress, BarColumn, TextColumn
from storage.tracker import Tracker
from config import CLEAN_DIR, SUPER_DIR, DB_PATH

console = Console()


async def print_dashboard(tracker: Tracker, deduplicator=None, active_scrapers=None):
    """Prints a beautiful live table of ingestion progress."""
    os.system("cls" if os.name == "nt" else "clear")
    
    # 1. Title Panel
    title = "[bold cyan]Senti AI V2 - Phase 11 Ingestion Pipeline[/bold cyan]\n" \
            "[dim]Download -> Clean -> Filter -> Deduplicate -> Store (Continuous Pass)[/dim]"
    console.print(Panel(title, border_style="cyan"))
    
    # 2. Get Stats from Tracker
    stats = await tracker.get_stats()
    per_source = stats.get("per_source", {})
    
    # 3. Create Scraper Table
    table = Table(title="Ingestion Sources Status", header_style="bold magenta", expand=True)
    table.add_column("Source ID", style="bold yellow")
    table.add_column("Queued URLs", justify="right", style="cyan")
    table.add_column("Fetched", justify="right", style="blue")
    table.add_column("Clean Docs", justify="right", style="green")
    table.add_column("Errors", justify="right", style="red")
    table.add_column("Words Ingested", justify="right", style="yellow")
    table.add_column("Status", style="bold green")
    
    total_queued = 0
    total_scraped = 0
    total_clean = 0
    total_error = 0
    total_words = 0
    
    # Merge active_scrapers to show "RUNNING" or "PENDING"
    active_set = active_scrapers or set()
    
    # List all sources
    all_sources = ["kenya_law", "cbk", "kra", "treasury", "parliament", "nse", "sasra", "cma", "ira", "knbs", "news", "swahili", "international"]
    for src in all_sources:
        s_data = per_source.get(src, {"queued": 0, "scraped": 0, "clean": 0, "errors": 0, "words": 0})
        
        queued = s_data["queued"]
        scraped = s_data["scraped"]
        clean = s_data["clean"]
        errors = s_data["errors"]
        words = s_data["words"]
        
        total_queued += queued
        total_scraped += scraped
        total_clean += clean
        total_error += errors
        total_words += words
        
        status = "[bold green]DONE[/bold green]"
        if src in active_set:
            status = "[bold yellow]RUNNING[/bold yellow]"
        elif queued == 0 and clean == 0:
            status = "[dim]IDLE[/dim]"
            
        table.add_row(
            src,
            f"{queued:,}",
            f"{scraped:,}",
            f"{clean:,}",
            f"{errors:,}",
            f"{words:,}",
            status
        )
        
    # Add Total row
    table.add_row(
        "[bold]TOTAL STREAM 1[/bold]",
        f"[bold]{total_queued:,}[/bold]",
        f"[bold]{total_scraped:,}[/bold]",
        f"[bold]{total_clean:,}[/bold]",
        f"[bold]{total_error:,}[/bold]",
        f"[bold]{total_words:,}[/bold]",
        "[bold green]ACTIVE[/bold green]"
    )
    
    console.print(table)
    
    # 4. Stream 2 (Superpacks) Stats
    superpack_count = count_files_lines(SUPER_DIR)
    
    # 5. Pipeline & Storage Stats Panel
    dupe_rate = "0.0%"
    if deduplicator:
        dupe_rate = deduplicator.stats().get("dupe_rate", "0.0%")
        
    s1_files = len(list(CLEAN_DIR.glob("*.jsonl.gz")))
    s2_files = len(list(SUPER_DIR.glob("*.jsonl.gz")))
    
    stats_text = (
        f"[bold green]Stream 1 (Kenya Pack):[/bold green] {total_clean:,} clean docs in {s1_files} compressed parts\n"
        f"[bold green]Stream 2 (Superpacks):[/bold green] {superpack_count:,} classifier examples in {s2_files} compressed parts\n"
        f"[bold blue]Deduplicator rate:[/bold blue] {dupe_rate} redundancy filtered\n"
        f"[bold yellow]SQLite index size:[/bold yellow] {get_db_size_kb():.1f} KB\n"
    )
    console.print(Panel(stats_text, title="Storage & Filters Summary", border_style="blue"))


LINE_COUNT_CACHE = {}  # key: (path, size, mtime), value: count

def count_files_lines(directory: Path) -> int:
    import gzip
    count = 0
    # Process gzip files
    for file in directory.glob("*.gz"):
        try:
            stat = file.stat()
            cache_key = (str(file), stat.st_size, stat.st_mtime)
            if cache_key in LINE_COUNT_CACHE:
                count += LINE_COUNT_CACHE[cache_key]
                continue
            
            file_count = 0
            with gzip.open(file, "rb") as f:
                while True:
                    block = f.read(1024 * 1024)
                    if not block:
                        break
                    file_count += block.count(b"\n")
            LINE_COUNT_CACHE[cache_key] = file_count
            count += file_count
        except Exception:
            pass
            
    # Process uncompressed jsonl files
    for file in directory.glob("*.jsonl"):
        try:
            stat = file.stat()
            cache_key = (str(file), stat.st_size, stat.st_mtime)
            if cache_key in LINE_COUNT_CACHE:
                count += LINE_COUNT_CACHE[cache_key]
                continue
                
            file_count = 0
            with open(file, "rb") as f:
                while True:
                    block = f.read(1024 * 1024)
                    if not block:
                        break
                    file_count += block.count(b"\n")
            LINE_COUNT_CACHE[cache_key] = file_count
            count += file_count
        except Exception:
            pass
            
    return count


def get_db_size_kb() -> float:
    try:
        return DB_PATH.stat().st_size / 1024.0
    except Exception:
        return 0.0
