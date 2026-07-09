"""
perception/ - per the brain/shujaa/ architecture: "Responsible for
transforming raw multimodal input (text, voice, images, documents, events,
tool results) into a normalized internal representation before reasoning
begins."

Honest scope: TEXT and TOOL_RESULT are implemented for real below. VOICE,
IMAGE, and DOCUMENT explicitly raise PerceptionError("not yet implemented")
rather than silently returning a fake normalization - nothing in this
codebase was confirmed this session to back voice/image ingestion, and
while models/senti_ml/Dockerfile.worker installs Tesseract OCR (suggesting
*something* does document/OCR processing somewhere), which worker owns
that endpoint wasn't verified, so wiring DOCUMENT to a guessed endpoint
would be worse than being explicit about the gap. EVENT is implemented
minimally (structural pass-through) since events are already
structured JSON by construction, not raw content needing interpretation.
"""
from dataclasses import dataclass, field
from enum import Enum
from typing import Any, Optional

import tool_use


class Modality(str, Enum):
    TEXT        = "text"
    TOOL_RESULT = "tool_result"
    EVENT       = "event"
    VOICE       = "voice"
    IMAGE       = "image"
    DOCUMENT    = "document"


_NOT_YET_IMPLEMENTED = {Modality.VOICE, Modality.IMAGE, Modality.DOCUMENT}


class PerceptionError(Exception):
    pass


@dataclass
class NormalizedPerception:
    modality:        Modality
    text:            str                    # always present - the text representation reasoning/narration consume
    structured:      dict = field(default_factory=dict)   # any structured data extracted, modality-specific shape
    source_metadata: dict = field(default_factory=dict)


def normalize_text(raw: str, metadata: Optional[dict] = None) -> NormalizedPerception:
    """Basic, real normalization: strip control characters and excess
    whitespace, normalize Unicode. Deliberately does NOT attempt language
    detection - every ml_workers/*.py request already carries an explicit
    `language` field (contracts.py) rather than inferring it, and this
    module follows that same convention rather than adding a second,
    possibly-disagreeing signal."""
    import re
    import unicodedata
    text = unicodedata.normalize("NFKC", raw)
    text = re.sub(r"[\x00-\x08\x0b\x0c\x0e-\x1f\x7f]", "", text)  # control chars, keep \n \t
    text = re.sub(r"[ \t]+", " ", text)
    text = re.sub(r"\n{3,}", "\n\n", text)
    text = text.strip()
    return NormalizedPerception(
        modality=Modality.TEXT,
        text=text,
        structured={"char_count": len(text), "line_count": text.count("\n") + 1},
        source_metadata=metadata or {},
    )


def normalize_tool_result(result: "tool_use.ToolResult") -> NormalizedPerception:
    """Turns a tool_use.ToolResult (Phase 1) into the same normalized
    shape as any other perception input, so reasoning/cognitive_core can
    consume tool output and text/voice/document input identically rather
    than needing modality-specific branches at every call site. This is
    the real integration point between perception/ and tool_use/."""
    data = result.data
    lines = [f"{k}: {v}" for k, v in data.items()] if isinstance(data, dict) else [str(data)]
    return NormalizedPerception(
        modality=Modality.TOOL_RESULT,
        text="\n".join(lines),
        structured=data if isinstance(data, dict) else {"value": data},
        source_metadata={"service": result.service, "endpoint": result.endpoint, "status_code": result.status_code},
    )


def normalize_event(event: dict) -> NormalizedPerception:
    """Events are already structured by construction (e.g. a webhook
    payload, a Kafka message) - this is a light pass-through that just
    guarantees the same NormalizedPerception shape, not a real
    transformation."""
    summary = event.get("type") or event.get("event_type") or "event"
    text = f"{summary}: " + ", ".join(f"{k}={v}" for k, v in event.items() if k not in ("type", "event_type"))
    return NormalizedPerception(modality=Modality.EVENT, text=text, structured=event)


def normalize(modality: Modality, raw: Any, metadata: Optional[dict] = None) -> NormalizedPerception:
    """Single entry point dispatching by modality. Raises PerceptionError
    for VOICE/IMAGE/DOCUMENT rather than guessing - see module docstring."""
    if modality in _NOT_YET_IMPLEMENTED:
        raise PerceptionError(
            f"modality '{modality.value}' is not implemented yet - no backing "
            f"service was confirmed for it. See module docstring for what was "
            f"checked (Tesseract OCR is installed in models/senti_ml/Dockerfile."
            f"worker, but which worker/endpoint owns document ingestion wasn't verified)."
        )
    if modality == Modality.TEXT:
        return normalize_text(raw, metadata)
    if modality == Modality.TOOL_RESULT:
        return normalize_tool_result(raw)
    if modality == Modality.EVENT:
        return normalize_event(raw)
    raise PerceptionError(f"unhandled modality '{modality.value}'")
