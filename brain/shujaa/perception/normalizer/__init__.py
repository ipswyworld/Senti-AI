"""
perception/normalizer/ - Standardizes text inputs (unicode normalization, control characters, excess whitespace).
"""
import re
import unicodedata
from typing import Optional

class NormalizerError(Exception):
    pass

def clean_text(raw: str) -> str:
    """
    Strips control characters, normalizes Unicode (NFKC), and simplifies excess whitespaces/newlines.
    """
    if not raw:
        return ""
    text = unicodedata.normalize("NFKC", raw)
    text = re.sub(r"[\x00-\x08\x0b\x0c\x0e-\x1f\x7f]", "", text)  # control chars, keep \n \t
    text = re.sub(r"[ \t]+", " ", text)
    text = re.sub(r"\n{3,}", "\n\n", text)
    return text.strip()

def normalize_metadata(meta: Optional[dict]) -> dict:
    """
    Cleans and guarantees dictionary format for metadata.
    """
    if not meta:
        return {}
    return {str(k): v for k, v in meta.items()}
