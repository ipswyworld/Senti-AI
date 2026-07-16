"""
perception/entity_extractor/ - Extracts structured entities (emails, amounts, dates, phone numbers, KRA PINs, MPesa IDs) using regex and rules.
"""
import re
from typing import Dict, Any, List

class EntityExtractorError(Exception):
    pass

# Pre-compiled regex patterns for financial, personal, and general entities
PATTERNS = {
    "email": re.compile(r"[a-zA-Z0-9_.+-]+@[a-zA-Z0-9-]+\.[a-zA-Z0-9-.]+"),
    "phone": re.compile(r"(?:\+254|0)[17]\d{8}\b"),  # Kenyan phone formats (07... or 01... or +2547...)
    "mpesa_code": re.compile(r"\b[A-Z0-9]{10}\b"),  # MPesa transaction code is typically 10 alpha-numeric characters (e.g. QX83JD82KS)
    "kra_pin": re.compile(r"\b[A-P]\d{9}[A-Z]\b", re.IGNORECASE),  # KRA PIN format (e.g., A123456789B)
    "amount": re.compile(r"\b(?:KES|USD|EUR)?\s*(?:\d{1,3}(?:,\d{3})+|\d+)(?:\.\d{2})?\b", re.IGNORECASE),
    "date": re.compile(r"\b\d{4}-\d{2}-\d{2}\b|\b\d{2}/\d{2}/\d{4}\b")
}

def extract_entities(text: str) -> Dict[str, List[str]]:
    """
    Scans the text for specific regex pattern entities and structures them.
    """
    extracted: Dict[str, List[str]] = {}
    
    for entity_name, pattern in PATTERNS.items():
        matches = pattern.findall(text)
        if matches:
            # Clean and deduplicate matches
            cleaned = list(set([m.strip() for m in matches if m.strip()]))
            if cleaned:
                extracted[entity_name] = cleaned

    return extracted
