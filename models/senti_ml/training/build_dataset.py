"""
Senti AI V2 — Full Dataset Builder
Primary source: scraped real documents
Secondary: synthetic (FEE math + safety — always included)

Run from: senti_v2/senti_ml/training/
Output:   data/senti_v2_train.jsonl
          data/senti_v2_eval.jsonl
          data/dataset_stats.json
"""
import json
import gzip
import random
import sys
import os
from pathlib import Path
from collections import Counter
from tqdm import tqdm
from rich.console import Console
from rich.table import Table
from rich.progress import track
import orjson

BASE_DIR  = Path(__file__).parent
DATA_DIR  = BASE_DIR / "data"
SCRAPE_DIR= BASE_DIR.parent / "data_pipeline" / "data" / "clean"
DATA_DIR.mkdir(parents=True, exist_ok=True)

sys.path.insert(0, str(BASE_DIR))

from fee_engine           import run_verification
from generators.fee_generator    import generate_all_fee_examples
from generators.safety_generator import generate_all_safety_examples
from generators.domain_generator import generate_all_domain_examples
from converters.doc_to_instruction import convert_document

SEED        = 42
EVAL_RATIO  = 0.06   # 6% eval
MIN_QUALITY = 0.40   # Minimum doc quality to include
MAX_FROM_SOURCE = 3000  # Cap per scrape source to avoid imbalance

console = Console()


def validate_example(ex: dict) -> bool:
    msgs    = ex.get("messages", [])
    if len(msgs) < 3:
        return False
    roles   = [m["role"] for m in msgs]
    if roles != ["system", "user", "assistant"]:
        return False
    content = msgs[2]["content"]
    if "<think>" not in content or "</think>" not in content:
        return False
    if len(msgs[1]["content"]) < 10:
        return False
    if len(content) < 80:
        return False
    # Must not have empty think block
    think_content = content.split("<think>")[1].split("</think>")[0].strip()
    if len(think_content) < 20:
        return False
    return True


def load_scraped_docs(scrape_dir: Path) -> list[dict]:
    """Load all scraped documents from JSONL.gz files."""
    docs   = []
    files  = []
    if scrape_dir.exists():
        files  = list(scrape_dir.glob("*.jsonl.gz")) + \
                 list(scrape_dir.glob("*.jsonl"))

    if not files:
        # Check fallback to the v1 migrated superpacks path if clean folder has no files
        v1_migrated_dir = BASE_DIR.parent / "superpacks"
        if v1_migrated_dir.exists():
            console.print(f"[yellow]clean directory has no files, falling back to {v1_migrated_dir}[/yellow]")
            files = list(v1_migrated_dir.rglob("*.jsonl.gz")) + list(v1_migrated_dir.rglob("*.jsonl"))

    if not files:
        console.print(f"[yellow]⚠ No scraped files found in {scrape_dir}[/yellow]")
        return []

    loaded_counts = Counter()
    for filepath in track(files, description="Loading scraped files"):
        open_fn = gzip.open if str(filepath).endswith(".gz") else open
        try:
            with open_fn(filepath, "rb") as f:
                for line in f:
                    try:
                        doc = orjson.loads(line)
                        source = doc.get("source", "scraped")
                        if loaded_counts[source] >= MAX_FROM_SOURCE * 1.5:
                            continue
                        # Support both v2 doc structure and v1 migrated structure
                        text = doc.get("text", "") or doc.get("content", "")
                        if isinstance(text, dict):
                            text = text.get("raw_text", "") or text.get("text", "")
                        
                        if text:
                            # Normalize structure for convert_document
                            norm_doc = {
                                "text": text,
                                "source": source,
                                "language": doc.get("language", "en"),
                                "domains": [doc.get("domain", "general")],
                                "doc_type": "article",
                                "url": doc.get("source_url", ""),
                                "quality_score": doc.get("quality_score", 0.8)
                            }
                            if norm_doc.get("quality_score", 0) >= MIN_QUALITY:
                                docs.append(norm_doc)
                                loaded_counts[source] += 1
                    except Exception:
                        continue
        except Exception as e:
            console.print(f"[red]Error reading {filepath}: {e}[/red]")

    console.print(f"[green]✓ Loaded {len(docs):,} scraped documents[/green]")
    return docs


def convert_scraped_docs(docs: list[dict]) -> list[dict]:
    """Convert scraped documents to instruction examples."""
    examples      = []
    source_counts = Counter()

    console.print("[cyan]Converting scraped docs to instruction examples...[/cyan]")

    for doc in track(docs, description="Converting documents"):
        source = doc.get("source", "unknown")

        # Cap per source to prevent imbalance
        if source_counts[source] >= MAX_FROM_SOURCE:
            continue

        converted = convert_document(doc)
        valid     = [e for e in converted if validate_example(e)]
        examples.extend(valid)
        source_counts[source] += len(valid)

    console.print(f"[green]✓ Generated {len(examples):,} examples from scraped docs[/green]")

    # Show source breakdown
    table = Table(title="Examples per source")
    table.add_column("Source",   style="cyan")
    table.add_column("Examples", style="green", justify="right")
    for src, count in source_counts.most_common(15):
        table.add_row(src, str(count))
    console.print(table)

    return examples


def balance_dataset(examples: list[dict]) -> list[dict]:
    """Balance by domain and language.

    No per-domain cap: an earlier version capped every domain at 3,000 to
    stop tax/law from dominating, but that also silently threw away real
    scraped examples once a domain hit 3,000, and 3,000 is too thin a slice
    of a real training run to treat as a ceiling worth enforcing. The floor
    that matters (every one of the 19 canonical domains reaching at least
    ~5,000 examples) is now the synthetic generator's job
    (generators/domain_generator.py, TARGET_PER_DOMAIN) rather than
    something this function can create by truncating - it can only remove
    examples, never add them. This function is kept as the domain-bucketing
    step (and the place to reintroduce a cap later if a single domain ever
    balloons unreasonably) but currently passes every example through.
    """
    domain_buckets  = {}
    lang_buckets    = {}

    for ex in examples:
        d = ex.get("domain", "general")
        l = ex.get("language", "en")
        domain_buckets.setdefault(d, []).append(ex)
        lang_buckets.setdefault(l, []).append(ex)

    balanced = []
    for domain, bucket in domain_buckets.items():
        balanced.extend(bucket)

    # Ensure minimum language coverage
    sw_examples = lang_buckets.get("sw", [])
    sheng_examples = lang_buckets.get("sheng", [])
    sw_sheng_count = len(sw_examples) + len(sheng_examples)
    total          = len(balanced)

    # If SW/Sheng < 10% of dataset, note it
    if sw_sheng_count < total * 0.10:
        console.print(
            f"[yellow]Note: SW/Sheng is {sw_sheng_count/max(total,1):.1%} of dataset. "
            f"Consider adding more Swahili content.[/yellow]"
        )

    return balanced


def build():
    console.print("\n[bold blue]" + "="*60 + "[/bold blue]")
    console.print("[bold blue]SENTI AI V2 — DATASET BUILD[/bold blue]")
    console.print("[bold blue]" + "="*60 + "[/bold blue]\n")

    # ── STEP 1: Verify FEE engine ─────────────────────────────
    console.print("[bold]Step 1/6:[/bold] Verifying FEE engine...")
    run_verification()

    # ── STEP 2: Generate synthetic (non-negotiable) ───────────
    console.print("\n[bold]Step 2/6:[/bold] Generating synthetic examples...")
    synthetic = []
    fee_examples    = generate_all_fee_examples()
    safety_examples = generate_all_safety_examples()
    domain_examples = generate_all_domain_examples()
    synthetic.extend(fee_examples)
    synthetic.extend(safety_examples)
    synthetic.extend(domain_examples)

    console.print(f"  FEE:     [green]{len(fee_examples):,}[/green] (verified math)")
    console.print(f"  Safety:  [green]{len(safety_examples):,}[/green] (adversarial)")
    console.print(f"  Domain:  [green]{len(domain_examples):,}[/green] (knowledge)")
    console.print(f"  Total:   [green]{len(synthetic):,}[/green] synthetic examples")

    # ── STEP 3: Load + convert scraped docs ───────────────────
    console.print("\n[bold]Step 3/6:[/bold] Loading scraped data...")
    scraped_docs     = load_scraped_docs(SCRAPE_DIR)

    console.print("\n[bold]Step 4/6:[/bold] Converting to instruction examples...")
    scraped_examples = convert_scraped_docs(scraped_docs)

    # ── STEP 5: Combine + balance ─────────────────────────────
    console.print("\n[bold]Step 5/6:[/bold] Combining and balancing...")
    all_examples = synthetic + scraped_examples
    random.seed(SEED)
    random.shuffle(all_examples)

    # Validate all
    valid    = [e for e in all_examples if validate_example(e)]
    dropped  = len(all_examples) - len(valid)
    console.print(f"  Valid:   {len(valid):,}")
    console.print(f"  Dropped: {dropped:,}")

    balanced = balance_dataset(valid)

    # ── STEP 6: Split + write ─────────────────────────────────
    console.print("\n[bold]Step 6/6:[/bold] Writing dataset files...")
    random.shuffle(balanced)

    eval_size  = max(5, int(len(balanced) * EVAL_RATIO)) # use small minimum eval size for mock runs
    eval_set   = balanced[:eval_size]
    train_set  = balanced[eval_size:]

    # Write train
    train_path = DATA_DIR / "senti_v2_train.jsonl"
    with open(train_path, "w", encoding="utf-8") as f:
        for ex in train_set:
            # Keep only messages for training (strip metadata)
            f.write(json.dumps({"messages": ex["messages"]}, ensure_ascii=False) + "\n")

    # Write eval (keep metadata for analysis)
    eval_path = DATA_DIR / "senti_v2_eval.jsonl"
    with open(eval_path, "w", encoding="utf-8") as f:
        for ex in eval_set:
            f.write(json.dumps(ex, ensure_ascii=False) + "\n")

    # ── STATS ────────────────────────────────────────────────
    domain_dist = Counter(e.get("domain", "general") for e in balanced)
    lang_dist   = Counter(e.get("language", "en")    for e in balanced)
    source_dist = Counter(e.get("source", "unknown") for e in balanced)

    stats = {
        "total":       len(balanced),
        "train":       len(train_set),
        "eval":        len(eval_set),
        "synthetic":   len(synthetic),
        "from_scrape": len(scraped_examples),
        "domains":     dict(domain_dist.most_common()),
        "languages":   dict(lang_dist),
        "sources":     dict(source_dist.most_common(10)),
    }

    with open(DATA_DIR / "dataset_stats.json", "w") as f:
        json.dump(stats, f, indent=2)

    # Token estimate
    sample_tokens = 0
    for ex in balanced[:200]:
        text  = " ".join(m["content"] for m in ex["messages"])
        sample_tokens += len(text.split()) * 1.3
    avg_tokens = sample_tokens / max(len(balanced[:200]), 1)
    total_tokens = int(avg_tokens * len(balanced))

    # ── FINAL REPORT ─────────────────────────────────────────
    console.print("\n[bold green]" + "="*60 + "[/bold green]")
    console.print("[bold green]✅ DATASET BUILD COMPLETE[/bold green]")
    console.print("[bold green]" + "="*60 + "[/bold green]")

    table = Table(show_header=False)
    table.add_column(style="cyan")
    table.add_column(style="green", justify="right")
    table.add_row("Train examples",  f"{len(train_set):,}")
    table.add_row("Eval examples",   f"{len(eval_set):,}")
    table.add_row("Total examples",  f"{len(balanced):,}")
    table.add_row("Synthetic (FEE + safety)", f"{len(synthetic):,}")
    table.add_row("From scraped docs",         f"{len(scraped_examples):,}")
    table.add_row("Scraped docs processed",    f"{len(scraped_docs):,}")
    table.add_row("Est. total tokens",         f"~{total_tokens:,}")
    table.add_row("Train file",                str(train_path))
    table.add_row("Eval file",                 str(eval_path))
    console.print(table)

    console.print("\n[bold]Top domains:[/bold]")
    for domain, count in domain_dist.most_common(8):
        bar = "█" * min(count // 50, 30)
        console.print(f"  {domain:<20} {count:>5}  {bar}")

    console.print("\n[bold]Languages:[/bold]")
    for lang, count in lang_dist.most_common():
        pct = count / len(balanced) * 100
        console.print(f"  {lang:<10} {count:>5} ({pct:.1f}%)")

    console.print(f"\n[bold cyan]NEXT STEPS:[/bold cyan]")
    console.print("  1. Upload to Kaggle:")
    console.print("       python upload_to_kaggle.py")
    console.print("  2. Open senti_v2_training.ipynb in Kaggle")
    console.print("  3. Set accelerator: T4 x2")
    console.print("  4. Run all cells")

    return stats


if __name__ == "__main__":
    build()
