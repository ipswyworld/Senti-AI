#!/usr/bin/env python3
"""
Migrate senti_ai (v1) data into senti_v2 superpacks.

Three data streams:
  1. Training JSONL (system/user/assistant) → superpacks/shared/training/
  2. Domain modules (15 senti* dirs) → superpacks/{domain}/knowledge/
  3. Senti Markets (knowledge, data_lake, intelligence) → superpacks/markets/
  4. Global knowledge packs (25 categories) → superpacks/{domain}/knowledge/

Deduplication: SHA-256 of normalized text content.
Output: gzipped JSONL shards (50MB uncompressed each).
"""

import json, gzip, hashlib, os, sys, time, glob
from pathlib import Path
from datetime import datetime, timezone

V1_ROOT = Path(r"c:\Users\LENOVO\Desktop\senti_ai")
V2_SUPERPACKS = Path(r"c:\Users\LENOVO\Desktop\senti_v2\senti_ml\superpacks")
V2_DATA_SUPERPACKS = Path(r"c:\Users\LENOVO\Desktop\senti_v2\senti_ml\data_pipeline\data\superpacks")

SHARD_MAX_BYTES = 50 * 1024 * 1024  # 50MB per shard uncompressed

# ── Domain mapping from senti_ai module names to v2 pack names ──
DOMAIN_MAP = {
    "sentibanking":    "credit",      # banking → credit pack in v2
    "sentitax":        "tax",
    "sentiinsurance":  "risk",         # insurance → risk pack
    "sentilaw":        "shared",       # law → shared (cross-domain)
    "senticredit":     "credit",
    "sentirisk":       "risk",
    "sentiwealth":     "planning",     # wealth → planning pack
    "sentiaccounting": "tax",          # accounting → tax pack
    "sentiplan":       "planning",
    "sentibiz":        "shared",       # biz → shared
    "senticorporate":  "shared",       # corporate → shared
    "sentiglobal":     "shared",       # global → shared
    "senticoach":      "planning",     # coach → planning
    "senticommunity":  "shared",       # community → shared
    "sentianalysis":   "markets",      # analysis → markets pack
}

# ── Global knowledge pack category → v2 domain mapping ──
KNOWLEDGE_CATEGORY_MAP = {
    "accounting":          "tax",
    "banking":             "credit",
    "behavioral_finance":  "markets",
    "compliance":          "shared",
    "corporate_finance":   "shared",
    "crypto":              "markets",
    "derivatives":         "markets",
    "esg":                 "shared",
    "forex":               "markets",
    "fundamental_analysis":"markets",
    "general":             "shared",
    "instruments":         "markets",
    "insurance":           "risk",
    "islamic_finance":     "shared",
    "macro":               "markets",
    "markets":             "markets",
    "payments":            "credit",
    "personal_finance":    "planning",
    "portfolio":           "markets",
    "project_finance":     "shared",
    "real_estate":         "planning",
    "risk":                "risk",
    "standards":           "shared",
    "tax":                 "tax",
    "technical_analysis":  "markets",
}


class ShardWriter:
    """Writes deduplicated JSONL shards per domain."""

    def __init__(self, base_dir: Path, prefix: str):
        self.base_dir = base_dir
        self.prefix = prefix
        self.base_dir.mkdir(parents=True, exist_ok=True)
        self.seen_hashes = set()
        self.shard_idx = 0
        self.current_bytes = 0
        self.current_file = None
        self.total_records = 0
        self.total_dupes = 0
        self._load_existing_hashes()
        self._open_next_shard()

    def _load_existing_hashes(self):
        """Load hashes from existing shards to avoid cross-stream dupes."""
        for gz_path in sorted(self.base_dir.glob(f"{self.prefix}_*.jsonl.gz")):
            try:
                with gzip.open(gz_path, "rt", encoding="utf-8") as f:
                    for line in f:
                        line = line.strip()
                        if not line:
                            continue
                        h = hashlib.sha256(line.encode("utf-8")).hexdigest()
                        self.seen_hashes.add(h)
                # track shard index
                name = gz_path.stem.replace(".jsonl", "")
                parts = name.split("_")
                try:
                    idx = int(parts[-1])
                    self.shard_idx = max(self.shard_idx, idx + 1)
                except ValueError:
                    pass
            except Exception:
                pass
        if self.seen_hashes:
            print(f"    [{self.prefix}] Loaded {len(self.seen_hashes)} existing hashes, starting at shard {self.shard_idx}")

    def _open_next_shard(self):
        if self.current_file:
            self.current_file.close()
        path = self.base_dir / f"{self.prefix}_{self.shard_idx:04d}.jsonl.gz"
        self.current_file = gzip.open(path, "at", encoding="utf-8")
        self.current_bytes = 0

    def write(self, record: dict) -> bool:
        """Write a record. Returns True if written, False if duplicate."""
        line = json.dumps(record, ensure_ascii=False)
        h = hashlib.sha256(line.encode("utf-8")).hexdigest()
        if h in self.seen_hashes:
            self.total_dupes += 1
            return False
        self.seen_hashes.add(h)
        line_bytes = len(line.encode("utf-8"))

        if self.current_bytes + line_bytes > SHARD_MAX_BYTES:
            self.shard_idx += 1
            self._open_next_shard()

        self.current_file.write(line + "\n")
        self.current_bytes += line_bytes
        self.total_records += 1
        return True

    def close(self):
        if self.current_file:
            self.current_file.close()
            self.current_file = None


def normalize_training_record(record: dict) -> dict:
    """Convert v1 training format (system/user/assistant) to v2 text format."""
    parts = []
    if record.get("system"):
        parts.append(f"[SYSTEM] {record['system']}")
    if record.get("user"):
        parts.append(f"[USER] {record['user']}")
    if record.get("assistant"):
        parts.append(f"[ASSISTANT] {record['assistant']}")
    text = "\n\n".join(parts)

    out = {
        "text": text,
        "source": "senti_v1_training",
        "domain": record.get("metadata", {}).get("discipline", "general").lower(),
        "quality_score": record.get("metadata", {}).get("quality_score", 0.8),
        "language": record.get("metadata", {}).get("language", "en"),
        "country": record.get("metadata", {}).get("country", "KE"),
        "migrated_at": datetime.now(timezone.utc).isoformat(),
    }
    return out


def normalize_domain_doc(record: dict, domain: str, source_file: str) -> dict:
    """Convert v1 domain JSON doc to v2 text format."""
    text = ""
    if isinstance(record.get("content"), dict):
        text = record["content"].get("raw_text", "") or record["content"].get("text", "")
    elif isinstance(record.get("content"), str):
        text = record["content"]
    elif isinstance(record.get("text"), str):
        text = record["text"]
    elif isinstance(record.get("raw_text"), str):
        text = record["raw_text"]

    if not text or len(text.strip()) < 50:
        return None

    source_info = record.get("source", {})
    if isinstance(source_info, str):
        source_info = {"name": source_info}

    return {
        "text": text.strip(),
        "source": f"senti_v1_{domain}",
        "domain": domain,
        "jurisdiction": source_info.get("jurisdiction", ""),
        "quality_score": source_info.get("quality_score", 0.7),
        "source_url": source_info.get("url", ""),
        "source_file": source_file,
        "migrated_at": datetime.now(timezone.utc).isoformat(),
    }


def normalize_markets_intelligence(record: dict) -> dict:
    """Convert markets intelligence rules to v2 format."""
    text_parts = []
    for key in ["name", "description", "condition", "signal", "explanation", "recommendation"]:
        if record.get(key):
            text_parts.append(f"{key.upper()}: {record[key]}")
    text = "\n".join(text_parts)
    if len(text.strip()) < 30:
        return None
    return {
        "text": text.strip(),
        "source": "senti_v1_markets_intelligence",
        "domain": "markets",
        "quality_score": 0.85,
        "migrated_at": datetime.now(timezone.utc).isoformat(),
    }


def normalize_knowledge_pack_doc(record: dict, category: str) -> dict:
    """Convert global knowledge pack JSONL to v2 format."""
    text = ""
    if isinstance(record, dict):
        text = record.get("text", "") or record.get("content", "") or record.get("raw_text", "")
        if isinstance(text, dict):
            text = text.get("raw_text", "") or text.get("text", "")
    if not text or len(str(text).strip()) < 50:
        return None
    return {
        "text": str(text).strip(),
        "source": f"senti_v1_knowledge_{category}",
        "domain": KNOWLEDGE_CATEGORY_MAP.get(category, "shared"),
        "quality_score": 0.75,
        "migrated_at": datetime.now(timezone.utc).isoformat(),
    }


def migrate_training_data(writers: dict):
    """Stream 1: Training JSONL files."""
    print("\n═══ STREAM 1: Training JSONL Files ═══")

    train_dir = V1_ROOT / "senti" / "sentillm" / "data" / "train"
    kaggle_file = V1_ROOT / "kaggle_training_data.jsonl"

    files_to_process = []
    if train_dir.exists():
        files_to_process.extend(sorted(train_dir.glob("*.jsonl")))
    if kaggle_file.exists():
        files_to_process.append(kaggle_file)

    for fpath in files_to_process:
        print(f"  Processing: {fpath.name} ({fpath.stat().st_size / 1024 / 1024:.1f} MB)")
        count = 0
        with open(fpath, "r", encoding="utf-8") as f:
            for line in f:
                line = line.strip()
                if not line:
                    continue
                try:
                    record = json.loads(line)
                except json.JSONDecodeError:
                    continue

                # Detect format
                if "system" in record or "user" in record or "assistant" in record:
                    normalized = normalize_training_record(record)
                    domain = normalized.get("domain", "shared")
                elif "text" in record:
                    normalized = {
                        "text": record["text"],
                        "source": "senti_v1_training",
                        "domain": record.get("domain", "shared"),
                        "quality_score": record.get("quality_score", record.get("score", 0.8)),
                        "migrated_at": datetime.now(timezone.utc).isoformat(),
                    }
                    domain = normalized["domain"]
                elif "query" in record:
                    # Superpack classifier format
                    normalized = {
                        "text": record["query"],
                        "source": "senti_v1_classifier",
                        "domain": record.get("domain", "shared"),
                        "relevant": record.get("relevant", True),
                        "quality_score": record.get("score", 0.8),
                        "migrated_at": datetime.now(timezone.utc).isoformat(),
                    }
                    domain = normalized["domain"]
                else:
                    continue

                # Map domain to pack
                pack = _domain_to_pack(domain)
                if pack not in writers:
                    writers[pack] = ShardWriter(V2_SUPERPACKS / pack / "v1_migrated", f"v1_train_{pack}")
                writers[pack].write(normalized)
                count += 1

        print(f"    → {count} records processed")


def migrate_domain_modules(writers: dict):
    """Stream 2: Domain-specific modules (sentibanking, sentitax, etc.)."""
    print("\n═══ STREAM 2: Domain Modules (15 senti* dirs) ═══")

    for module_name, pack_name in DOMAIN_MAP.items():
        module_dir = V1_ROOT / module_name / "cleaned"
        if not module_dir.exists():
            module_dir = V1_ROOT / module_name  # fallback to root

        json_files = list(module_dir.glob("*.json"))
        if not json_files:
            json_files = list((V1_ROOT / module_name).rglob("*.json"))

        if not json_files:
            print(f"  [{module_name}] No JSON files found, skipping")
            continue

        print(f"  [{module_name}] → {pack_name} pack ({len(json_files)} files)")
        count = 0

        if pack_name not in writers:
            writers[pack_name] = ShardWriter(V2_SUPERPACKS / pack_name / "v1_migrated", f"v1_{pack_name}")

        for fpath in json_files:
            try:
                with open(fpath, "r", encoding="utf-8") as f:
                    data = json.load(f)
            except (json.JSONDecodeError, UnicodeDecodeError):
                continue

            records = [data] if isinstance(data, dict) else data if isinstance(data, list) else []
            for rec in records:
                if not isinstance(rec, dict):
                    continue
                normalized = normalize_domain_doc(rec, pack_name, fpath.name)
                if normalized:
                    writers[pack_name].write(normalized)
                    count += 1

        print(f"    → {count} records migrated")


def migrate_senti_markets(writers: dict):
    """Stream 3: Senti Markets data (knowledge, data_lake, intelligence)."""
    print("\n═══ STREAM 3: Senti Markets ═══")

    pack = "markets"
    if pack not in writers:
        writers[pack] = ShardWriter(V2_SUPERPACKS / pack / "v1_migrated", f"v1_{pack}")

    # 3a: Knowledge base (6367 files, 348 MB)
    knowledge_dir = V1_ROOT / "senti_markets" / "knowledge"
    if knowledge_dir.exists():
        print(f"  [markets/knowledge] Scanning...")
        count = 0
        for fpath in knowledge_dir.rglob("*"):
            if not fpath.is_file():
                continue
            try:
                if fpath.suffix == ".json":
                    with open(fpath, "r", encoding="utf-8") as f:
                        data = json.load(f)
                    records = [data] if isinstance(data, dict) else data if isinstance(data, list) else []
                    for rec in records:
                        if not isinstance(rec, dict):
                            continue
                        text = rec.get("text", "") or rec.get("content", "") or json.dumps(rec)
                        if len(str(text).strip()) < 50:
                            continue
                        writers[pack].write({
                            "text": str(text).strip(),
                            "source": "senti_v1_markets_knowledge",
                            "domain": "markets",
                            "quality_score": 0.8,
                            "source_file": fpath.name,
                            "migrated_at": datetime.now(timezone.utc).isoformat(),
                        })
                        count += 1
                elif fpath.suffix in (".txt", ".md"):
                    text = fpath.read_text(encoding="utf-8", errors="ignore")
                    if len(text.strip()) < 50:
                        continue
                    writers[pack].write({
                        "text": text.strip(),
                        "source": "senti_v1_markets_knowledge",
                        "domain": "markets",
                        "quality_score": 0.75,
                        "source_file": fpath.name,
                        "migrated_at": datetime.now(timezone.utc).isoformat(),
                    })
                    count += 1
            except Exception:
                continue
        print(f"    → {count} knowledge records")

    # 3b: Data lake (10154 files, 627 MB)
    data_lake_dir = V1_ROOT / "senti_markets" / "data_lake"
    if data_lake_dir.exists():
        print(f"  [markets/data_lake] Scanning...")
        count = 0
        for fpath in data_lake_dir.rglob("*.json"):
            try:
                with open(fpath, "r", encoding="utf-8") as f:
                    data = json.load(f)
                records = [data] if isinstance(data, dict) else data if isinstance(data, list) else []
                for rec in records:
                    if not isinstance(rec, dict):
                        continue
                    # Data lake entries have various schemas
                    text_parts = []
                    for k in ["title", "summary", "content", "text", "description", "analysis", "raw_text"]:
                        if rec.get(k) and isinstance(rec[k], str):
                            text_parts.append(rec[k])
                    text = "\n\n".join(text_parts)
                    if len(text.strip()) < 50:
                        # Try serializing the whole record
                        text = json.dumps(rec, indent=2, ensure_ascii=False)
                    if len(text.strip()) < 50:
                        continue
                    writers[pack].write({
                        "text": text.strip(),
                        "source": "senti_v1_markets_datalake",
                        "domain": "markets",
                        "quality_score": 0.7,
                        "source_file": fpath.name,
                        "layer": fpath.parent.name,
                        "migrated_at": datetime.now(timezone.utc).isoformat(),
                    })
                    count += 1
            except Exception:
                continue
        print(f"    → {count} data lake records")

    # 3c: Intelligence rules (JSONL files)
    rules_dir = V1_ROOT / "senti_markets" / "intelligence" / "rules"
    if rules_dir.exists():
        print(f"  [markets/intelligence] Scanning rules...")
        count = 0
        for fpath in rules_dir.glob("*.jsonl"):
            with open(fpath, "r", encoding="utf-8") as f:
                for line in f:
                    line = line.strip()
                    if not line:
                        continue
                    try:
                        record = json.loads(line)
                    except json.JSONDecodeError:
                        continue
                    normalized = normalize_markets_intelligence(record)
                    if normalized:
                        writers[pack].write(normalized)
                        count += 1
        print(f"    → {count} intelligence rules")

    # 3d: Markets cleaned data (13 JSON files in data_lake root-level cleaned)
    cleaned_dir = V1_ROOT / "senti_markets" / "cleaned"
    if cleaned_dir.exists():
        print(f"  [markets/cleaned] Scanning...")
        count = 0
        for fpath in cleaned_dir.rglob("*.json"):
            try:
                with open(fpath, "r", encoding="utf-8") as f:
                    data = json.load(f)
                records = [data] if isinstance(data, dict) else data if isinstance(data, list) else []
                for rec in records:
                    if not isinstance(rec, dict):
                        continue
                    normalized = normalize_domain_doc(rec, "markets", fpath.name)
                    if normalized:
                        writers[pack].write(normalized)
                        count += 1
            except Exception:
                continue
        print(f"    → {count} cleaned records")


def migrate_global_knowledge_packs(writers: dict):
    """Stream 4: Global knowledge packs (25 categories)."""
    print("\n═══ STREAM 4: Global Knowledge Packs (25 categories) ═══")

    packs_dir = V1_ROOT / "senti" / "sentillm" / "data" / "senti" / "knowledge" / "packs" / "global"
    if not packs_dir.exists():
        print("  Global knowledge packs directory not found, skipping")
        return

    for category_dir in sorted(packs_dir.iterdir()):
        if not category_dir.is_dir():
            continue
        category = category_dir.name
        pack_name = KNOWLEDGE_CATEGORY_MAP.get(category, "shared")

        files = list(category_dir.glob("*.jsonl"))
        if not files:
            continue

        if pack_name not in writers:
            writers[pack_name] = ShardWriter(V2_SUPERPACKS / pack_name / "v1_migrated", f"v1_{pack_name}")

        count = 0
        for fpath in files:
            with open(fpath, "r", encoding="utf-8") as f:
                for line in f:
                    line = line.strip()
                    if not line:
                        continue
                    try:
                        record = json.loads(line)
                    except json.JSONDecodeError:
                        continue
                    normalized = normalize_knowledge_pack_doc(record, category)
                    if normalized:
                        writers[pack_name].write(normalized)
                        count += 1

        if count:
            print(f"  [{category}] → {pack_name} ({count} records)")


def _domain_to_pack(domain: str) -> str:
    """Map a domain string to v2 pack name."""
    domain = domain.lower().replace(" ", "_")
    direct = {
        "tax": "tax", "paye": "tax", "vat": "tax", "income_tax": "tax",
        "accounting": "tax", "audit": "tax",
        "credit": "credit", "banking": "credit", "lending": "credit",
        "loan": "credit", "mortgage": "credit", "payments": "credit",
        "risk": "risk", "insurance": "risk", "compliance": "risk",
        "markets": "markets", "trading": "markets", "forex": "markets",
        "equities": "markets", "crypto": "markets", "derivatives": "markets",
        "technical_analysis": "markets", "fundamental_analysis": "markets",
        "portfolio": "markets", "investment": "markets",
        "planning": "planning", "wealth": "planning", "retirement": "planning",
        "budgeting": "planning", "personal_finance": "planning",
        "real_estate": "planning",
    }
    return direct.get(domain, "shared")


def main():
    start = time.time()
    print("╔══════════════════════════════════════════════════╗")
    print("║   SENTI V1 → V2 DATA MIGRATION                 ║")
    print("╠══════════════════════════════════════════════════╣")
    print(f"║ Source: {V1_ROOT}")
    print(f"║ Target: {V2_SUPERPACKS}")
    print("╚══════════════════════════════════════════════════╝")

    writers = {}

    try:
        migrate_training_data(writers)
        migrate_domain_modules(writers)
        migrate_senti_markets(writers)
        migrate_global_knowledge_packs(writers)
    finally:
        # Close all writers and print summary
        print("\n═══════════════════════════════════════════════════")
        print("                  MIGRATION SUMMARY")
        print("═══════════════════════════════════════════════════")

        total_records = 0
        total_dupes = 0
        for pack_name, writer in sorted(writers.items()):
            writer.close()
            total_records += writer.total_records
            total_dupes += writer.total_dupes
            # Count output size
            out_dir = V2_SUPERPACKS / pack_name / "v1_migrated"
            out_size = sum(f.stat().st_size for f in out_dir.glob("*.jsonl.gz")) if out_dir.exists() else 0
            print(f"  {pack_name:12s} │ {writer.total_records:>8,} records │ {writer.total_dupes:>6,} dupes │ {out_size/1024/1024:>7.1f} MB gz")

        elapsed = time.time() - start
        print(f"\n  TOTAL: {total_records:,} records migrated, {total_dupes:,} duplicates skipped")
        print(f"  TIME:  {elapsed:.1f}s")

        # Also show existing v2 data for context
        print("\n  V2 EXISTING DATA (for reference):")
        clean_dir = Path(r"c:\Users\LENOVO\Desktop\senti_v2\senti_ml\data_pipeline\data\clean")
        sp_dir = Path(r"c:\Users\LENOVO\Desktop\senti_v2\senti_ml\data_pipeline\data\superpacks")
        for d, label in [(clean_dir, "clean"), (sp_dir, "superpacks")]:
            if d.exists():
                size = sum(f.stat().st_size for f in d.rglob("*") if f.is_file())
                print(f"    {label}: {size/1024/1024:.1f} MB")

    print("\n✅ Migration complete!")


if __name__ == "__main__":
    main()
