"""
perception/attachment_handler/ - Routes raw files to specific perception engines.
"""
import os
import mimetypes
from typing import Any, Optional, Dict
from perception.document import parse_document
from perception.vision import process_image
from perception.voice import transcribe_voice

class AttachmentError(Exception):
    pass

async def handle_attachment(
    content: bytes,
    filename: str,
    mime_type: Optional[str] = None,
    **kwargs
) -> Dict[str, Any]:
    """
    Decides the modality of an attachment based on mime_type/filename suffix
    and delegates to the appropriate sub-perception system.
    Returns a unified dict containing the extracted text and structured metadata.
    """
    if not mime_type:
        mime_type, _ = mimetypes.guess_type(filename)
    
    mime_type = (mime_type or "").lower()
    suffix = os.path.splitext(filename)[1].lower()

    try:
        if mime_type.startswith("image/") or suffix in (".png", ".jpg", ".jpeg", ".gif", ".tiff", ".webp", ".bmp"):
            # Vision
            text, meta = await process_image(content, mime_type=mime_type, filename=filename, **kwargs)
            return {
                "modality": "image",
                "text": text,
                "structured": meta,
                "filename": filename,
                "mime_type": mime_type or "image/jpeg"
            }
        elif mime_type.startswith("audio/") or mime_type.startswith("video/") or suffix in (".wav", ".mp3", ".ogg", ".flac", ".m4a", ".aac"):
            # Voice
            text, meta = await transcribe_voice(content, filename=filename, **kwargs)
            return {
                "modality": "voice",
                "text": text,
                "structured": meta,
                "filename": filename,
                "mime_type": mime_type or "audio/wav"
            }
        else:
            # Document (CSV, XLS, XLSX, PDF, DOCX, TXT, etc.)
            text, meta = await parse_document(content, filename=filename, mime_type=mime_type, **kwargs)
            return {
                "modality": "document",
                "text": text,
                "structured": meta,
                "filename": filename,
                "mime_type": mime_type or "application/octet-stream"
            }
    except Exception as e:
        raise AttachmentError(f"Attachment handler failed for {filename}: {e}") from e
