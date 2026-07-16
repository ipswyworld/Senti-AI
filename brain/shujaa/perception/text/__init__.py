"""
perception/text/ - Processes and normalizes plain text inputs.
"""
from typing import Dict, Any
from perception.normalizer import clean_text

class TextPerceptionError(Exception):
    pass

SWAHILI_KEYWORDS = {"habari", "sauti", "kazi", "pesa", "shilingi", "habari gani", "jambo", "mambo", "sacco", "harambee"}

def process_text(raw: str, metadata: dict = None) -> Dict[str, Any]:
    """
    Normalizes the text input and extracts basic features (casing, word count, language hint).
    """
    normalized = clean_text(raw)
    words = normalized.split()
    
    # Simple language hint detection
    lang_hint = "en"
    words_set = {w.lower().strip(",.?!()\"'") for w in words}
    if words_set.intersection(SWAHILI_KEYWORDS):
        lang_hint = "sw"
        
    return {
        "text": normalized,
        "char_count": len(normalized),
        "word_count": len(words),
        "language_hint": lang_hint,
        "metadata": metadata or {}
    }
