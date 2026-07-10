# knowledge/ingestion/images.py
#
# Real OCR text extraction, general-purpose (not the bookkeeping-specific
# structured-field extraction models/senti_ml/business/ocr_engine.py
# does). Same graceful-degradation pattern that file already established:
# real when pytesseract + the Tesseract binary are available, an honest
# IngestionError (not a silent empty result) when they aren't - so a
# caller can tell "no text found in this image" apart from "OCR isn't
# configured in this environment."

import logging
from .base import IngestionSource, IngestedDocument, IngestionError

logger = logging.getLogger("knowledge.ingestion.images")

try:
    import pytesseract
    from PIL import Image
    HAS_TESSERACT = True
except ImportError:
    HAS_TESSERACT = False
    logger.warning("pytesseract/PIL not installed - image ingestion will raise IngestionError until configured")


class ImageIngestionSource(IngestionSource):

    @property
    def media_type(self) -> str:
        return "images"

    async def ingest(self, raw: bytes, filename: str = "image", source_url: str = None, **kwargs) -> list[IngestedDocument]:
        if not HAS_TESSERACT:
            raise IngestionError(
                "OCR not available: pytesseract/PIL not installed, or the Tesseract binary "
                "isn't on PATH. Install both `pip install pytesseract pillow` and the Tesseract "
                "engine itself (a separate system package) to enable image ingestion."
            )

        import io
        try:
            image = Image.open(io.BytesIO(raw))
            text = pytesseract.image_to_string(image)
        except Exception as e:
            raise IngestionError(f"OCR extraction failed for {filename}: {e}") from e

        doc = IngestedDocument(
            text=text, source="images", source_url=source_url,
            metadata={"filename": filename},
        )
        return [doc] if doc.is_valid() else []
