"""
Scrape output validator - run this before training/build_dataset.py.

Checks every .jsonl / .jsonl.gz file in data/clean/ against the schema
build_dataset.py::load_scraped_docs and converters/doc_to_instruction.py
actually expect (see data_pipeline/README.md for the schema itself), and
reports what would happen to each line without running the real conversion
pipeline. Catches malformed JSON, missing/empty required fields, and quality
scores that will get a document silently dropped, so a bad scrape run is
visible before it burns a full dataset rebuild.

Deliberately ASCII-only in every printed string. A Unicode arrow/checkmark
crashed this exact class of script on a Windows cp1252 console earlier in
this project (see index.css / mojibake fix history) - not repeating that
here, since this needs to run reliably in whatever terminal the scraper
operator happens to have open, not just a UTF-8 one.

Usage:
    python models/senti_ml/data_pipeline/validate_scrape.py
    python models/senti_ml/data_pipeline/validate_scrape.py --strict   # exit 1 on warnings too, not just errors
"""
import argparse
import gzip
import json
import sys
from collections import Counter
from pathlib import Path

BASE_DIR  = Path(__file__).parent
CLEAN_DIR = BASE_DIR / "data" / "clean"

# Mirrors training MIN_QUALITY thresholds. The converter's own check is
# quality < 0.35; build_dataset.py's loader additionally requires >= 0.40
# (MIN_QUALITY) before a doc even reaches the converter. 0.40 is the
# effective floor - use it here rather than the more lenient 0.35 so this
# validator's "will be dropped" count matches what actually happens.
MIN_QUALITY = 0.40
MIN_TEXT_LEN = 200

# Duplicated from brain/shujaa/ml_workers/contracts.py::VALID_DOMAINS.
# That file is the source of truth - update here if it changes there.
VALID_DOMAINS = {
    "tax", "credit", "risk", "law", "markets", "planning",
    "banking", "insurance", "pensions", "remittances", "islamic",
    "accounting", "analysis", "wealth", "biz", "corporate",
    "global", "community", "coach",
}
VALID_LANGUAGES = {"en", "sw", "sheng"}

# Separator used inside problem messages, and split back apart when
# categorizing for the "most common issues" summary. Kept as a distinct
# constant so the message format and the parsing stay in sync deliberately
# rather than by accident.
SEP = " -- "


def load_lines(path: Path):
    open_fn = gzip.open if path.name.endswith(".gz") else open
    with open_fn(path, "rt", encoding="utf-8", errors="replace") as f:
        for lineno, line in enumerate(f, start=1):
            line = line.strip()
            if not line:
                continue
            yield lineno, line


def validate_doc(doc: dict) -> list[str]:
    """Return a list of problems found with one document. Empty = clean."""
    problems = []

    text = doc.get("text", "") or doc.get("content", "")
    if isinstance(text, dict):
        text = text.get("raw_text", "") or text.get("text", "")
    if not text:
        problems.append(f"missing text{SEP}no 'text' or 'content' field, line will be silently skipped")
    elif len(text) < MIN_TEXT_LEN:
        problems.append(f"text too short{SEP}{len(text)} chars < {MIN_TEXT_LEN}, dropped by convert_document")

    domain = doc.get("domain", "general")
    if domain not in VALID_DOMAINS:
        problems.append(f"domain not recognized{SEP}'{domain}' not in VALID_DOMAINS, won't count toward any curriculum-stage total")

    language = doc.get("language", "en")
    if language not in VALID_LANGUAGES:
        problems.append(f"language not recognized{SEP}'{language}' not one of {sorted(VALID_LANGUAGES)}, treated as English by convert_document")

    quality = doc.get("quality_score", 0.8)
    if not isinstance(quality, (int, float)):
        problems.append(f"quality_score not numeric{SEP}'{quality}' will likely crash the real pipeline")
    elif quality < MIN_QUALITY:
        problems.append(f"quality_score too low{SEP}{quality} < {MIN_QUALITY}, document dropped entirely")

    if not doc.get("source_url") and not doc.get("source"):
        problems.append(f"missing source{SEP}both 'source' and 'source_url' missing, falls back to 'source': 'scraped', loses source-specific question templates")

    return problems


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--strict", action="store_true", help="exit 1 on warnings too, not just hard errors")
    args = parser.parse_args()

    if not CLEAN_DIR.exists():
        print(f"[FAIL] {CLEAN_DIR} does not exist yet. Create it and drop .jsonl/.jsonl.gz files in before validating.")
        sys.exit(1)

    files = sorted(list(CLEAN_DIR.glob("*.jsonl")) + list(CLEAN_DIR.glob("*.jsonl.gz")))
    if not files:
        print(f"[FAIL] No .jsonl or .jsonl.gz files found in {CLEAN_DIR}")
        sys.exit(1)

    total_lines       = 0
    total_json_errors = 0
    total_clean       = 0
    total_with_warn   = 0
    total_would_drop  = 0
    domain_counts     = Counter()
    source_counts     = Counter()
    language_counts   = Counter()
    all_problems      = Counter()

    for path in files:
        print(f"\n=== {path.relative_to(BASE_DIR)} ===")
        file_lines = 0
        file_json_errors = 0
        for lineno, raw in load_lines(path):
            file_lines += 1
            total_lines += 1
            try:
                doc = json.loads(raw)
            except json.JSONDecodeError as e:
                file_json_errors += 1
                total_json_errors += 1
                if file_json_errors <= 5:
                    print(f"  line {lineno}: INVALID JSON -- {e}")
                continue

            if not isinstance(doc, dict):
                total_json_errors += 1
                print(f"  line {lineno}: JSON is not an object (got {type(doc).__name__})")
                continue

            problems = validate_doc(doc)
            domain_counts[doc.get("domain", "general")] += 1
            source_counts[doc.get("source", "scraped")] += 1
            language_counts[doc.get("language", "en")] += 1

            would_drop = any("dropped" in p or "silently skipped" in p for p in problems)
            if would_drop:
                total_would_drop += 1
            if problems:
                total_with_warn += 1
                for p in problems:
                    label = p.split(SEP)[0]
                    all_problems[label] += 1
            else:
                total_clean += 1

        if file_json_errors:
            print(f"  {file_json_errors} line(s) with invalid JSON in this file")
        print(f"  {file_lines} lines read")

    print("\n" + "=" * 60)
    print("SUMMARY")
    print("=" * 60)
    print(f"Files scanned:        {len(files)}")
    print(f"Total lines:          {total_lines}")
    print(f"Invalid JSON lines:   {total_json_errors}")
    print(f"Clean documents:      {total_clean}")
    print(f"With warnings:        {total_with_warn}")
    print(f"Will be dropped:      {total_would_drop}  (missing/short text or quality_score below threshold)")

    print(f"\nBy domain (top 20):")
    for domain, count in domain_counts.most_common(20):
        flag = "" if domain in VALID_DOMAINS else "  <- NOT in VALID_DOMAINS"
        print(f"  {domain:15s} {count:6d}{flag}")

    print(f"\nBy source (top 15):")
    for source, count in source_counts.most_common(15):
        print(f"  {source:15s} {count:6d}")

    print(f"\nBy language:")
    for lang, count in language_counts.most_common():
        print(f"  {lang:15s} {count:6d}")

    if all_problems:
        print(f"\nMost common issues:")
        for issue, count in all_problems.most_common(10):
            print(f"  {count:6d}x  {issue}")

    print("=" * 60)

    hard_failure = total_json_errors > 0
    soft_failure = args.strict and total_with_warn > 0
    if hard_failure:
        print(f"\n[FAIL] {total_json_errors} line(s) have invalid JSON - fix before running build_dataset.py")
        sys.exit(1)
    if soft_failure:
        print(f"\n[FAIL] --strict mode: {total_with_warn} document(s) have warnings")
        sys.exit(1)

    print(f"\n[OK] No invalid JSON. {total_would_drop} document(s) will be silently dropped by the real pipeline - see counts above.")
    sys.exit(0)


if __name__ == "__main__":
    main()
