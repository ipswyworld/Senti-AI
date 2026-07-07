"""
Upload Senti V2 training dataset to Kaggle.
Creates a new dataset version if already exists.

Prerequisites:
  1. Install kaggle CLI: pip install kaggle
  2. Create API token at: https://www.kaggle.com/settings/account
  3. Save to: ~/.kaggle/kaggle.json
     (Windows: C:/Users/LENOVO/.kaggle/kaggle.json)

     Contents: {"username": "YOUR_USERNAME", "key": "YOUR_KEY"}

Run: python upload_to_kaggle.py
"""
import os
import json
import shutil
from pathlib import Path
from datetime import datetime

DATA_DIR     = Path(__file__).parent / "data"
UPLOAD_DIR   = Path(__file__).parent / "kaggle_upload"
DATASET_NAME = "senti-v2-training-data"

# ── LOAD STATS ───────────────────────────────────────────────

stats_file = DATA_DIR / "dataset_stats.json"
stats = {}
if stats_file.exists():
    with open(stats_file) as f:
        stats = json.load(f)

# ── VERIFY FILES ─────────────────────────────────────────────

train_file = DATA_DIR / "senti_v2_train.jsonl"
eval_file  = DATA_DIR / "senti_v2_eval.jsonl"

if not train_file.exists():
    print("❌ Training file not found. Run build_dataset.py first.")
    exit(1)

train_size = train_file.stat().st_size // 1024 // 1024
eval_size  = eval_file.stat().st_size // 1024 // 1024

print(f"Dataset files ready:")
print(f"  Train: {train_file} ({train_size}MB)")
print(f"  Eval:  {eval_file}  ({eval_size}MB)")
print(f"  Examples: {stats.get('train', 0):,} train | {stats.get('eval', 0):,} eval")

# ── PREPARE UPLOAD DIR ────────────────────────────────────────

UPLOAD_DIR.mkdir(exist_ok=True)
shutil.copy2(train_file, UPLOAD_DIR / "senti_v2_train.jsonl")
shutil.copy2(eval_file,  UPLOAD_DIR / "senti_v2_eval.jsonl")
shutil.copy2(stats_file, UPLOAD_DIR / "dataset_stats.json")

# ── DATASET METADATA ─────────────────────────────────────────

username = input("Enter your Kaggle username: ").strip()
if not username:
    print("❌ Username required")
    exit(1)

metadata = {
    "title":       "Senti AI V2 Training Data",
    "id":          f"{username}/{DATASET_NAME}",
    "licenses": [{"name": "CC0-1.0"}],
    "description": (
        f"Senti-Shujaa V2 training data for Kenya finance intelligence.\n"
        f"Train: {stats.get('train', 0):,} examples | "
        f"Eval: {stats.get('eval', 0):,} examples\n"
        f"Sources: Kenya Law, CBK, KRA, SASRA, business news, Swahili content\n"
        f"Format: ChatML instruction-following with <think> reasoning traces\n"
        f"Generated: {datetime.now().strftime('%Y-%m-%d')}"
    ),
    "keywords": [
        "nlp", "finance", "kenya", "sft",
        "instruction-tuning", "reasoning"
    ],
}

with open(UPLOAD_DIR / "dataset-metadata.json", "w") as f:
    json.dump(metadata, f, indent=2)

# ── UPLOAD ────────────────────────────────────────────────────

print(f"\nUploading to Kaggle as: {username}/{DATASET_NAME}")
print("This may take a few minutes...\n")

try:
    from kaggle.api.kaggle_api_extended import KaggleApi
    api = KaggleApi()
    api.authenticate()

    # Check if dataset exists
    try:
        api.dataset_status(username, DATASET_NAME)
        # Exists — create new version
        print("Dataset exists. Creating a new version...")
        api.dataset_create_version(
            str(UPLOAD_DIR),
            version_notes=f"Updated Senti AI V2 training data on {datetime.now().strftime('%Y-%m-%d %H:%M:%S')}",
            dir_mode="zip"
        )
        print("✅ New dataset version uploaded successfully!")
    except Exception:
        # Doesn't exist — create new dataset
        print("Dataset does not exist. Creating new dataset...")
        api.dataset_create_new(
            str(UPLOAD_DIR),
            dir_mode="zip"
        )
        print("✅ New dataset created and uploaded successfully!")
except Exception as e:
    print(f"❌ Error uploading to Kaggle: {e}")
