"""
Finance relevance filter.
Scores each document on how financially relevant it is.
"""
import sys
from pathlib import Path
sys.path.append(str(Path(__file__).parent.parent))

from config import FINANCE_KEYWORDS_EN, FINANCE_KEYWORDS_SW
import re
from typing import Tuple


# High-value Kenya-specific terms (weight 2x)
HIGH_VALUE_TERMS = {
    "paye", "kra", "itax", "nssf", "sha", "nhif", "housing levy",
    "tot", "turnover tax", "vat", "excise duty",
    "sacco", "sasra", "par 30", "par 90", "portfolio at risk",
    "cbk", "central bank of kenya", "cma", "ira", "nse",
    "finance act", "budget", "treasury", "fiscal",
    "mpesa", "m-pesa", "mobile money", "agency banking",
    "equity bank", "kcb", "cooperative bank", "standard chartered kenya",
    "nairobi securities exchange", "nse", "stockbroker",
    "east africa community", "eac", "comesa", "region",
    "shilling", "ksh", "kes", "kenya shilling",
}

# Terms that are NOT finance (penalize)
NON_FINANCE_TERMS = {
    "celebrity", "entertainment", "sports", "football",
    "music", "movie", "film", "gossip", "fashion",
    "recipe", "cooking", "health tip",
}


def score_relevance(text: str, source_domain: list = None) -> Tuple[float, list]:
    """
    Score a document's financial relevance.
    Returns (score 0-1, matched_keywords).
    """
    if not text:
        return 0.0, []

    text_lower   = text.lower()
    words        = set(text_lower.split())
    word_count   = len(text_lower.split())

    if word_count < 30:
        return 0.0, []

    matched = []
    score   = 0.0

    # English keyword hits
    for kw in FINANCE_KEYWORDS_EN:
        if kw in text_lower:
            weight = 2.0 if kw in HIGH_VALUE_TERMS else 1.0
            score += weight
            matched.append(kw)

    # Swahili keyword hits
    for kw in FINANCE_KEYWORDS_SW:
        if kw in text_lower:
            score += 1.5  # Weight SW higher (rarer)
            matched.append(f"sw:{kw}")

    # High-value term bonus
    hv_hits = sum(1 for t in HIGH_VALUE_TERMS if t in text_lower)
    score   += hv_hits * 1.5

    # Non-finance penalty
    nf_hits  = sum(1 for t in NON_FINANCE_TERMS if t in text_lower)
    score   -= nf_hits * 3.0

    # Normalize by document length
    score = min(score / max(word_count / 100, 1.0), 10.0)
    score = max(0.0, min(1.0, score / 10.0))

    # Boost if source domain is explicitly finance
    if source_domain and any(d in source_domain for d in
        ["tax", "credit", "banking", "markets", "insurance"]):
        score = min(1.0, score * 1.2)

    return score, list(set(matched))[:20]


def is_relevant(text: str, threshold: float = 0.15,
                source_domain: list = None) -> bool:
    score, _ = score_relevance(text, source_domain)
    return score >= threshold
