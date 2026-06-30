"""
Quality scoring for scraped documents.
Filters out garbage: auto-generated text, spam, etc.
"""
import re
import math
from typing import Tuple


def score_quality(text: str) -> Tuple[float, list]:
    """
    Multi-factor quality score.
    Returns (score 0-1, quality_issues).
    """
    if not text:
        return 0.0, ["empty"]

    issues   = []
    penalties = 0.0
    words    = text.split()
    chars    = len(text)

    # ── Length checks ────────────────────────────────────────
    if chars < 200:
        return 0.0, ["too_short"]
    if chars > 500_000:
        text  = text[:500_000]
        issues.append("truncated")

    # ── Word count ───────────────────────────────────────────
    wc = len(words)
    if wc < 30:
        return 0.1, ["word_count_low"]

    # ── Repetition check ─────────────────────────────────────
    unique_words  = len(set(w.lower() for w in words))
    diversity     = unique_words / max(wc, 1)
    if diversity < 0.3:
        penalties += 0.3
        issues.append("low_diversity")

    # ── Line quality ─────────────────────────────────────────
    lines     = [l.strip() for l in text.split("\n") if l.strip()]
    avg_line  = sum(len(l) for l in lines) / max(len(lines), 1)
    if avg_line < 20:
        penalties += 0.2
        issues.append("short_lines")  # Could be a list scrape or menu

    # ── Noise patterns ────────────────────────────────────────
    noise_patterns = [
        (r'Click here', 0.05),
        (r'Subscribe now', 0.05),
        (r'Privacy policy', 0.02),
        (r'Terms and conditions', 0.02),
        (r'All rights reserved', 0.02),
        (r'404', 0.1),
        (r'Page not found', 0.3),
        (r'Access denied', 0.4),
    ]
    for pattern, penalty in noise_patterns:
        if re.search(pattern, text, re.IGNORECASE):
            penalties += penalty
            if penalty >= 0.3:
                issues.append(f"noise:{pattern}")

    # ── Sentence structure ────────────────────────────────────
    sentences = re.split(r'[.!?]+', text)
    avg_sent  = sum(len(s.split()) for s in sentences) / max(len(sentences), 1)
    if avg_sent < 5:
        penalties += 0.1
        issues.append("fragment_sentences")

    # ── Number density (finance docs have numbers) ────────────
    number_count  = len(re.findall(r'\b\d+(?:[,\.]\d+)?\b', text))
    number_density = number_count / max(wc, 1)

    # ── Compute final score ───────────────────────────────────
    base_score = 1.0
    base_score -= penalties
    base_score  = max(0.0, min(1.0, base_score))

    return base_score, issues
