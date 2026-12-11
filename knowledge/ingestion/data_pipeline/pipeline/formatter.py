"""
Format cleaned documents into training-ready JSONL.
Two formats: pretraining (raw text) + instruction (Q&A).
"""
import json
from datetime import datetime
from typing import Optional


def _jsonl(doc: dict) -> bytes:
    # Compact UTF-8 JSON line; the previous third-party encoder was dropped (PYSEC-2026-4403/4405).
    return json.dumps(doc, ensure_ascii=False, separators=(",", ":")).encode("utf-8") + b"\n"


def format_pretraining_doc(
    text:         str,
    source:       str,
    url:          str,
    language:     str,
    domains:      list,
    quality_score:float,
    date:         Optional[str] = None,
    doc_type:     str = "article",
    metadata:     dict = None,
) -> bytes:
    """
    Format as pretraining document.
    Used for the Kenya Pack (general knowledge base).
    """
    doc = {
        "text":          text,
        "source":        source,
        "url":           url,
        "language":      language,
        "domains":       domains,
        "quality_score": round(quality_score, 4),
        "date":          date or datetime.now().strftime("%Y-%m-%d"),
        "doc_type":      doc_type,
        "char_count":    len(text),
        "word_count":    len(text.split()),
    }
    if metadata:
        doc["metadata"] = metadata

    return _jsonl(doc)


def format_instruction_doc(
    question:     str,
    answer:       str,
    think:        str,
    source:       str,
    language:     str,
    domain:       str,
    verified:     bool = False,
) -> bytes:
    """
    Format as instruction-following example with reasoning trace.
    Used for fine-tuning the Senti-Shujaa reasoner.
    """
    try:
        from training.system_prompt import SYSTEM_PROMPT
    except ImportError:
        SYSTEM_PROMPT = (
            "You are Senti-Shujaa, a financial reasoning assistant specializing in Kenyan finance. "
            "Help the user step-by-step using local context."
        )

    doc = {
        "messages": [
            {"role": "system",    "content": SYSTEM_PROMPT},
            {"role": "user",      "content": question},
            {"role": "assistant", "content": f"<think>\n{think}\n</think>\n\n{answer}"},
        ],
        "source":   source,
        "language": language,
        "domain":   domain,
        "verified": verified,
    }
    return _jsonl(doc)


def format_superpack_doc(
    query:    str,
    domain:   str,
    relevant: bool,
    context:  str,
    source:   str,
    score:    float = 0.0,
) -> bytes:
    """Format for superpack classifier training."""
    doc = {
        "query":    query,
        "domain":   domain,
        "relevant": relevant,
        "context":  context[:1000],
        "source":   source,
        "score":    round(score, 4),
    }
    return _jsonl(doc)
