"""
perception/ - per the brain/shujaa/ architecture: "Responsible for
transforming raw multimodal input (text, voice, images, documents, events,
tool results) into a normalized internal representation before reasoning
begins."

Final Remediation Part 1 correction (2026-07-17): the previous version of
this file claimed VOICE/IMAGE/DOCUMENT were "not yet implemented - nothing
in this codebase was confirmed this session to back voice/image
ingestion." That was wrong - real, working implementations already exist
as sibling submodules and were simply never wired into this dispatcher:
- perception/voice/transcribe_voice() - real OpenAI Whisper API + Google
  Web Speech (via SpeechRecognition) transcription, graceful fallback.
- perception/vision/process_image() - real Tesseract OCR + Claude Vision
  image understanding, graceful fallback.
- perception/document/parse_document() - real PDF (pdfplumber)/DOCX
  (python-docx)/CSV/Excel (pandas) parsing.
All three raise their own real, specific exceptions (VoiceError,
VisionError, DocumentParserError) when their optional dependency isn't
installed - not silently faked - so PerceptionError below now wraps
those instead of pre-emptively refusing to call real code.
"""
import asyncio
from dataclasses import dataclass, field
from enum import Enum
from typing import Any, Optional

import tool_use
from perception.voice import transcribe_voice, VoiceError
from perception.vision import process_image, VisionError
from perception.document import parse_document, DocumentParserError


class Modality(str, Enum):
    TEXT        = "text"
    TOOL_RESULT = "tool_result"
    EVENT       = "event"
    VOICE       = "voice"
    IMAGE       = "image"
    DOCUMENT    = "document"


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


async def normalize_voice(raw: bytes, metadata: Optional[dict] = None) -> NormalizedPerception:
    """Real transcription via perception/voice's transcribe_voice() -
    OpenAI Whisper API or local Google Web Speech, not reimplemented here.
    `raw` is the audio file's bytes; `metadata` may carry filename/
    language/use_whisper_api, all passed straight through."""
    metadata = metadata or {}
    try:
        text, transcribe_meta = await transcribe_voice(
            raw,
            filename=metadata.get("filename", "voice.wav"),
            language=metadata.get("language", "en-US"),
            use_whisper_api=metadata.get("use_whisper_api", False),
        )
    except VoiceError as e:
        raise PerceptionError(f"voice transcription failed: {e}") from e
    return NormalizedPerception(
        modality=Modality.VOICE,
        text=text,
        structured=transcribe_meta,
        source_metadata=metadata,
    )


async def normalize_image(raw: bytes, metadata: Optional[dict] = None) -> NormalizedPerception:
    """Real OCR/vision via perception/vision's process_image() - Tesseract
    OCR and/or Claude Vision, not reimplemented here. `raw` is the image
    file's bytes."""
    metadata = metadata or {}
    try:
        text, vision_meta = await process_image(
            raw,
            mime_type=metadata.get("mime_type", "image/jpeg"),
            filename=metadata.get("filename", "image.jpg"),
            prompt=metadata.get("prompt"),
            use_llm=metadata.get("use_llm", False),
        )
    except VisionError as e:
        raise PerceptionError(f"image processing failed: {e}") from e
    return NormalizedPerception(
        modality=Modality.IMAGE,
        text=text,
        structured=vision_meta,
        source_metadata=metadata,
    )


async def normalize_document(raw: bytes, metadata: Optional[dict] = None) -> NormalizedPerception:
    """Real document parsing via perception/document's parse_document() -
    PDF/DOCX/CSV/Excel/plain text, not reimplemented here. Image-format
    documents (scanned invoices etc.) fall through to normalize_image()'s
    OCR path instead, since parse_document() only handles structured
    document formats, not raster images."""
    metadata = metadata or {}
    filename = metadata.get("filename", "document")
    mime_type = metadata.get("mime_type", "")
    if mime_type.startswith("image/"):
        return await normalize_image(raw, metadata)
    try:
        text, doc_meta = await parse_document(raw, filename=filename, mime_type=mime_type)
    except DocumentParserError as e:
        raise PerceptionError(f"document parsing failed: {e}") from e
    return NormalizedPerception(
        modality=Modality.DOCUMENT,
        text=text,
        structured=doc_meta,
        source_metadata=metadata,
    )


def normalize(modality: Modality, raw: Any, metadata: Optional[dict] = None) -> NormalizedPerception:
    """Single entry point dispatching by modality. VOICE/IMAGE/DOCUMENT
    delegate to real async submodule functions - since this dispatcher
    itself is sync (matching every existing caller, which doesn't await
    it), those three run their real async implementation to completion
    via asyncio.run()/get_event_loop() before returning, same as any
    other blocking-from-the-caller's-perspective normalization here."""
    if modality == Modality.TEXT:
        return normalize_text(raw, metadata)
    if modality == Modality.TOOL_RESULT:
        return normalize_tool_result(raw)
    if modality == Modality.EVENT:
        return normalize_event(raw)
    if modality in (Modality.VOICE, Modality.IMAGE, Modality.DOCUMENT):
        coro = {
            Modality.VOICE:    normalize_voice,
            Modality.IMAGE:    normalize_image,
            Modality.DOCUMENT: normalize_document,
        }[modality](raw, metadata)
        try:
            loop = asyncio.get_running_loop()
        except RuntimeError:
            return asyncio.run(coro)
        else:
            # Already inside an event loop (the common case - cognitive_core's
            # think() loop is async) - callers there should await
            # normalize_voice/normalize_image/normalize_document directly
            # instead of this sync wrapper, since a running loop can't be
            # re-entered with asyncio.run().
            raise PerceptionError(
                f"normalize({modality.value}, ...) was called synchronously from "
                f"inside a running event loop - await normalize_{modality.value}(...) "
                f"directly instead (see perception/__init__.py)."
            )
    raise PerceptionError(f"unhandled modality '{modality.value}'")
