# knowledge/ingestion/registry.py
#
# Central registry for all ingestion sources, mirroring
# models/senti_ml/markets/sources/source_registry.py's own pattern:
# route by media type, don't make every caller import and instantiate
# each adapter directly.

import logging
from .base import IngestedDocument, IngestionError
from .documents import DocumentIngestionSource
from .spreadsheets import SpreadsheetIngestionSource
from .emails import EmailIngestionSource
from .websites import WebsiteIngestionSource
from .apis import ApiIngestionSource
from .databases import DatabaseIngestionSource
from .images import ImageIngestionSource
from .audio import AudioIngestionSource
from .video import VideoIngestionSource

logger = logging.getLogger("knowledge.ingestion.registry")


class IngestionRegistry:
    """All 9 media types named in SENTI_TODO.md Track 2 [Data/Analytics]
    #3 (apis, audio, databases, documents, emails, images, spreadsheets,
    videos, websites) - every one backed by a real adapter, no
    placeholders. Two (images, audio/video-via-audio) degrade honestly
    with a clear IngestionError when their optional system dependency
    (Tesseract binary, speech_recognition package) isn't present, rather
    than silently returning nothing."""

    def __init__(self):
        self.sources = {
            "documents":    DocumentIngestionSource(),
            "spreadsheets": SpreadsheetIngestionSource(),
            "emails":       EmailIngestionSource(),
            "websites":     WebsiteIngestionSource(),
            "apis":         ApiIngestionSource(),
            "databases":    DatabaseIngestionSource(),
            "images":       ImageIngestionSource(),
            "audio":        AudioIngestionSource(),
            "videos":       VideoIngestionSource(),
        }

    async def ingest(self, media_type: str, raw, **kwargs) -> list[IngestedDocument]:
        source = self.sources.get(media_type)
        if not source:
            raise IngestionError(
                f"unknown media_type '{media_type}' - valid types: {', '.join(self.sources.keys())}"
            )
        try:
            return await source.ingest(raw, **kwargs)
        except IngestionError:
            raise
        except Exception as e:
            # Any adapter-internal bug surfaces as a real IngestionError
            # rather than an unhandled exception crashing whatever batch
            # job called this - matches build_dataset.py's own
            # skip-and-continue resilience for a single bad input.
            logger.error(f"ingestion failed for media_type={media_type}: {e}")
            raise IngestionError(f"{media_type} ingestion failed: {e}") from e

    def infer_media_type(self, filename: str = None, content_type: str = None) -> str | None:
        """Best-effort media-type detection from a filename extension or
        an HTTP Content-Type header - a real, useful convenience so a
        caller with an uploaded file doesn't have to hardcode the
        media_type->extension mapping themselves."""
        ext_map = {
            ".pdf": "documents", ".docx": "documents",
            ".csv": "spreadsheets", ".xlsx": "spreadsheets", ".xls": "spreadsheets",
            ".eml": "emails",
            ".html": "websites", ".htm": "websites",
            ".jpg": "images", ".jpeg": "images", ".png": "images", ".bmp": "images", ".tiff": "images",
            ".wav": "audio", ".mp3": "audio", ".flac": "audio", ".ogg": "audio",
            ".mp4": "videos", ".mov": "videos", ".avi": "videos", ".mkv": "videos",
            ".json": "apis",
        }
        if filename:
            import os
            suffix = os.path.splitext(filename)[1].lower()
            if suffix in ext_map:
                return ext_map[suffix]

        content_type_map = {
            "application/pdf": "documents",
            "text/csv": "spreadsheets",
            "message/rfc822": "emails",
            "text/html": "websites",
            "application/json": "apis",
            "image/": "images",
            "audio/": "audio",
            "video/": "videos",
        }
        if content_type:
            for prefix, media_type in content_type_map.items():
                if content_type.startswith(prefix):
                    return media_type

        return None
