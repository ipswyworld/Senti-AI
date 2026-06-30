"""
Detect language: English, Swahili, Sheng, Mixed.
Custom classifier — langdetect alone is poor at Sheng.
"""
import sys
from pathlib import Path
sys.path.append(str(Path(__file__).parent.parent))

from langdetect import detect, LangDetectException
from config import FINANCE_KEYWORDS_SW, SHENG_MARKERS
from typing import Literal

LangCode = Literal["en", "sw", "sheng", "mixed", "other"]

# Extended Swahili markers
SWAHILI_HIGH_FREQ = {
    "na", "ya", "wa", "kwa", "ni", "au", "la", "za", "cha",
    "katika", "kuwa", "pia", "hii", "hiyo", "hizo", "ile",
    "kama", "ambayo", "ambayo", "sana", "zaidi", "mwaka",
    "shirika", "serikali", "watu", "nchi", "fedha", "pesa",
    "benki", "kodi", "mauzo", "biashara", "kampuni",
}


def detect_language(text: str) -> LangCode:
    """
    Multi-pass language detection.
    Priority: Sheng check → Swahili check → langdetect
    """
    if not text or len(text) < 20:
        return "other"

    text_lower = text.lower()
    words      = set(text_lower.split())

    # Check for Sheng markers (usually mixed with English + Swahili)
    sheng_hits = sum(1 for m in SHENG_MARKERS if m in text_lower)
    if sheng_hits >= 3:
        return "sheng"

    # Check Swahili finance markers
    sw_finance_hits = sum(1 for kw in FINANCE_KEYWORDS_SW if kw in text_lower)
    sw_grammar_hits = sum(1 for w in SWAHILI_HIGH_FREQ if w in words)

    if sw_finance_hits >= 3 or sw_grammar_hits >= 8:
        return "sw"

    # Fall back to langdetect
    try:
        lang = detect(text[:1000])  # Detect on first 1000 chars
        if lang == "sw":
            return "sw"
        elif lang == "en":
            return "en"
        elif lang in ("sw", "en"):
            return lang
        else:
            # Check if it has any English finance markers
            from config import FINANCE_KEYWORDS_EN
            en_hits = sum(1 for kw in list(FINANCE_KEYWORDS_EN)[:50] if kw in text_lower)
            return "en" if en_hits > 0 else "other"
    except LangDetectException:
        return "other"


def get_language_label(code: LangCode) -> str:
    return {
        "en":    "English",
        "sw":    "Swahili",
        "sheng": "Sheng",
        "mixed": "Mixed EN/SW",
        "other": "Other",
    }.get(code, "Unknown")
