"""
Base PyTorch classifier for all superpacks.
Tiny MLP: 8 inputs → 32 hidden → 3 outputs.
~500 parameters. Trains on CPU in < 30 seconds.
"""
import torch
import torch.nn as nn
import os
from pathlib import Path


DOMAIN_KEYWORDS: dict[str, list[str]] = {
    "tax":         ["paye","tot","vat","tax","kra","kodi","income","deduction","nssf","sha","levy"],
    "credit":      ["loan","sacco","par","credit","arrears","default","borrow","member","chama"],
    "risk":        ["risk","fraud","stress","concentration","exposure","loss","threat","audit"],
    "law":         ["legal","law","compliance","aml","kyc","regulation","contract","court","cbk"],
    "markets":     ["forex","nse","signal","invest","eur","usd","btc","stock","trade","rate"],
    "planning":    ["budget","plan","save","afford","spend","income","expense","goal","retirement"],
    "banking":     ["mpesa","bank","account","transfer","reconcile","statement","mobile money"],
    "insurance":   ["insurance","premium","policy","claim","cover","bima","underwrite"],
    "pensions":    ["pension","retirement","provident","nssf","annuity","corpus","retire"],
    "remittances": ["remit","send money","transfer","western union","worldremit","corridor"],
    "islamic":     ["murabaha","shariah","halal","riba","takaful","sukuk","interest-free"],
    "accounting":  ["bookkeeping","ledger","journal","debit","credit","balance sheet","p&l"],
    "analysis":    ["kpi","dashboard","analysis","performance","metric","benchmark","report"],
    "wealth":      ["wealth","portfolio","asset","net worth","t-bill","mmf","diversify"],
    "biz":         ["sme","merchant","supplier","procurement","inventory","cash flow","shop"],
    "corporate":   ["corporate","board","shareholders","dividend","valuation","merger"],
    "global":      ["global","international","forex","tariff","export","import","usd","eur"],
    "community":   ["chama","cooperative","dividend","group","member","savings","welfare"],
    "coach":       ["explain","what is","how does","teach","understand","learn","help me"],
}


class SentiFeedforward(nn.Module):
    def __init__(self, input_dim: int = 8, hidden_dim: int = 32, num_classes: int = 3):
        super().__init__()
        self.net = nn.Sequential(
            nn.Linear(input_dim, hidden_dim),
            nn.ReLU(),
            nn.Dropout(0.1),
            nn.Linear(hidden_dim, num_classes),
        )

    def forward(self, x: torch.Tensor) -> torch.Tensor:
        return self.net(x)


def text_to_features(text: str, keywords: list[str], feature_dim: int = 8) -> torch.Tensor:
    """Convert text to feature vector using keyword presence."""
    text_lower = text.lower()
    features   = [min(len(text) / 200.0, 1.0)]  # length feature

    for kw in keywords[:feature_dim - 1]:
        features.append(1.0 if kw in text_lower else 0.0)

    while len(features) < feature_dim:
        features.append(0.0)

    return torch.tensor(features[:feature_dim], dtype=torch.float32)


def load_model(domain: str, weights_dir: Path) -> SentiFeedforward | None:
    """Load trained weights for a domain. Returns None if not found."""
    weight_file = weights_dir / f"{domain}_model.pt"
    if not weight_file.exists():
        return None

    keywords  = DOMAIN_KEYWORDS.get(domain, [])
    input_dim = min(len(keywords) + 1, 8)
    model     = SentiFeedforward(input_dim=input_dim)

    try:
        state = torch.load(weight_file, map_location="cpu")
        model.load_state_dict(state)
        model.eval()
        return model
    except Exception:
        return None


def score_query(text: str, domain: str, model: SentiFeedforward | None) -> tuple[float, float]:
    """
    Score a query for a domain.
    Returns (score, confidence) both in [0, 1].
    Falls back to keyword scoring if model not available.
    """
    keywords = DOMAIN_KEYWORDS.get(domain, [])

    if model is not None:
        features = text_to_features(text, keywords)
        with torch.no_grad():
            logits = model(features.unsqueeze(0))
            probs  = torch.softmax(logits, dim=1)[0]
        score      = probs[1].item()  # class 1 = relevant
        confidence = float(probs.max().item())
        return score, confidence

    # Fallback: keyword-based scoring
    text_lower  = text.lower()
    hit_count   = sum(1 for kw in keywords if kw in text_lower)
    score       = min(hit_count / max(len(keywords), 1), 1.0)
    confidence  = 0.6 if score > 0.3 else 0.4
    return score, confidence
