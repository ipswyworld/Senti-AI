"""
Superpack V2 Training
Trains 19 tiny domain classifiers on V2 scraped + template data.
Each classifier: ~500 parameters, CPU-trainable in < 30 seconds.

Run: python train_superpacks.py
Output: ../superpacks/{domain}/weights/{domain}_model.pt
"""
import torch
import torch.nn as nn
import torch.optim as optim
from torch.utils.data import DataLoader, TensorDataset
import json
import gzip
import orjson
import random
import os
from pathlib import Path
from tqdm import tqdm
import sys

sys.path.insert(0, str(Path(__file__).parent.parent.parent))
from superpacks.shared.base_classifier import (
    SentiFeedforward, text_to_features, DOMAIN_KEYWORDS
)

SUPER_DIR   = Path(__file__).parent.parent.parent / "data_pipeline" / "data" / "superpacks"
WEIGHTS_DIR = Path(__file__).parent.parent.parent / "superpacks"
CLEAN_DIR   = Path(__file__).parent.parent.parent / "data_pipeline" / "data" / "clean"

EPOCHS      = 30
LR          = 0.005
BATCH_SIZE  = 32
MIN_EXAMPLES= 10   # Lowered to 10 for training run verification
RANDOM_SEED = 42

torch.manual_seed(RANDOM_SEED)
random.seed(RANDOM_SEED)

DOMAINS = list(DOMAIN_KEYWORDS.keys())


def load_domain_data(domain: str) -> tuple[list[str], list[int]]:
    """
    Load training data for a domain from:
    1. Superpack JSONL files (domain-specific)
    2. Scraped docs (classified by domain field)
    Returns: (texts, labels) where label 1=relevant, 0=not_relevant
    """
    texts  = []
    labels = []

    # 1. From superpack data
    domain_dir = SUPER_DIR / domain
    if domain_dir.exists():
        for f in domain_dir.glob("*.jsonl.gz"):
            try:
                with gzip.open(f) as fp:
                    for line in fp:
                        ex = orjson.loads(line)
                        texts.append(ex.get("query", ""))
                        labels.append(1 if ex.get("relevant", False) else 0)
            except Exception:
                pass
        for f in domain_dir.glob("*.jsonl"):
            try:
                with open(f) as fp:
                    for line in fp:
                        ex = json.loads(line)
                        texts.append(ex.get("query", ""))
                        labels.append(1 if ex.get("relevant", False) else 0)
            except Exception:
                pass

    # 2. From scraped corpus (positive examples for this domain)
    if CLEAN_DIR.exists():
        for f in list(CLEAN_DIR.glob("*.jsonl.gz"))[:20]:  # First 20 files only
            try:
                with gzip.open(f) as fp:
                    for i, line in enumerate(fp):
                        if i > 100:
                            break  # Limit per file
                        try:
                            doc = orjson.loads(line)
                            doc_domains = doc.get("domains", [])
                            text        = doc.get("text", "")[:300]
                            if not text:
                                continue
                            if domain in doc_domains:
                                texts.append(text)
                                labels.append(1)
                            elif len(texts) < 100:
                                # Use as negative example (different domain)
                                texts.append(text)
                                labels.append(0)
                        except Exception:
                            continue
            except Exception:
                pass

    # 3. Add template-based examples (always available)
    keywords = DOMAIN_KEYWORDS.get(domain, [])

    # Positive templates from keyword combinations
    pos_templates = [
        f"What is {kw} in Kenya?" for kw in keywords[:5]
    ] + [
        f"Calculate {kw} for KES 100,000" for kw in keywords[:3]
        if any(w in kw for w in ["tax","loan","rate","sacco","premium"])
    ] + [
        f"Explain {kw} regulations Kenya" for kw in keywords[:5]
    ]

    for t in pos_templates:
        texts.append(t)
        labels.append(1)

    # Negative: from other domains
    for other_domain, other_kws in list(DOMAIN_KEYWORDS.items())[:5]:
        if other_domain == domain:
            continue
        for kw in other_kws[:3]:
            texts.append(f"What is {kw} in Kenya?")
            labels.append(0)

    return texts, labels


def build_tensors(
    texts:  list[str],
    labels: list[int],
    domain: str,
) -> tuple[torch.Tensor, torch.Tensor]:
    """Convert text list to feature tensors."""
    keywords  = DOMAIN_KEYWORDS.get(domain, [])
    input_dim = min(len(keywords) + 1, 8)
    X = torch.stack([text_to_features(t, keywords, input_dim) for t in texts])
    y = torch.tensor(labels, dtype=torch.long)
    return X, y


def train_domain(domain: str) -> dict:
    """Train classifier for one domain. Returns metrics."""
    texts, labels = load_domain_data(domain)

    if len(texts) < MIN_EXAMPLES:
        return {
            "domain":  domain,
            "status":  "skipped",
            "reason":  f"Only {len(texts)} examples (need {MIN_EXAMPLES})",
        }

    # Balance classes
    pos_idx = [i for i, l in enumerate(labels) if l == 1]
    neg_idx = [i for i, l in enumerate(labels) if l == 0]
    min_class = min(len(pos_idx), len(neg_idx))

    if min_class == 0:
        return {"domain": domain, "status": "skipped", "reason": "No examples for one class"}

    random.shuffle(pos_idx)
    random.shuffle(neg_idx)
    bal_idx = pos_idx[:min_class] + neg_idx[:min_class]
    random.shuffle(bal_idx)

    texts_bal  = [texts[i] for i in bal_idx]
    labels_bal = [labels[i] for i in bal_idx]

    # 80/20 train/val split
    split  = int(len(texts_bal) * 0.8)
    t_text = texts_bal[:split];  t_labels = labels_bal[:split]
    v_text = texts_bal[split:];  v_labels = labels_bal[split:]

    keywords  = DOMAIN_KEYWORDS.get(domain, [])
    input_dim = min(len(keywords) + 1, 8)

    X_train, y_train = build_tensors(t_text, t_labels, domain)
    X_val,   y_val   = build_tensors(v_text, v_labels, domain)

    train_ds = TensorDataset(X_train, y_train)
    train_dl = DataLoader(train_ds, batch_size=BATCH_SIZE, shuffle=True)

    # Build model (binary: relevant=1, not_relevant=0)
    model     = SentiFeedforward(input_dim=input_dim, hidden_dim=32, num_classes=2)
    criterion = nn.CrossEntropyLoss()
    optimizer = optim.Adam(model.parameters(), lr=LR, weight_decay=1e-4)
    scheduler = optim.lr_scheduler.StepLR(optimizer, step_size=15, gamma=0.5)

    best_val_acc = 0.0
    best_state   = None

    for epoch in range(EPOCHS):
        model.train()
        for X_batch, y_batch in train_dl:
            optimizer.zero_grad()
            output = model(X_batch)
            loss   = criterion(output, y_batch)
            loss.backward()
            optimizer.step()
        scheduler.step()

        # Validation
        model.eval()
        with torch.no_grad():
            val_out     = model(X_val)
            val_pred    = val_out.argmax(dim=1)
            val_acc     = (val_pred == y_val).float().mean().item()
            if val_acc > best_val_acc:
                best_val_acc = val_acc
                best_state   = {k: v.clone() for k, v in model.state_dict().items()}

    # Save best weights
    if best_state:
        model.load_state_dict(best_state)

    weights_path = WEIGHTS_DIR / domain / "weights"
    weights_path.mkdir(parents=True, exist_ok=True)
    model_file   = weights_path / f"{domain}_model.pt"
    torch.save(model.state_dict(), model_file)

    return {
        "domain":       domain,
        "status":       "trained",
        "examples":     len(texts_bal),
        "val_accuracy": round(best_val_acc * 100, 1),
        "model_path":   str(model_file),
        "input_dim":    input_dim,
    }


def train_all():
    print("="*60)
    print("SUPERPACK V2 TRAINING — 19 DOMAIN CLASSIFIERS")
    print("="*60)
    print(f"Domains: {len(DOMAINS)}")
    print(f"Epochs per domain: {EPOCHS}")
    print()

    results = []
    for domain in tqdm(DOMAINS, desc="Training classifiers"):
        result = train_domain(domain)
        results.append(result)

        status = "✅" if result["status"] == "trained" else "⚠️"
        acc    = f" ({result.get('val_accuracy', '-')}% val acc)" if result["status"] == "trained" else ""
        examples = f" [{result.get('examples', 0)} examples]" if result["status"] == "trained" else f" [{result.get('reason', '')}]"
        print(f"  {status} {domain:<20}{acc}{examples}")

    # Summary
    trained = [r for r in results if r["status"] == "trained"]
    skipped = [r for r in results if r["status"] == "skipped"]

    print(f"\n{'='*60}")
    print(f"TRAINING COMPLETE")
    print(f"{'='*60}")
    print(f"  Trained:  {len(trained)}/{len(DOMAINS)} classifiers")
    print(f"  Skipped:  {len(skipped)} (insufficient data)")
    if trained:
        avg_acc = sum(r.get("val_accuracy", 0) for r in trained) / len(trained)
        print(f"  Avg val accuracy: {avg_acc:.1f}%")

    print(f"\nWeights saved to: {WEIGHTS_DIR}/{{domain}}/weights/")
    print(f"\nNEXT: Restart inference_host.py to load new weights")

    # Save results
    with open(Path(__file__).parent / "superpack_training_results.json", "w") as f:
        json.dump(results, f, indent=2)

    return results


if __name__ == "__main__":
    train_all()
