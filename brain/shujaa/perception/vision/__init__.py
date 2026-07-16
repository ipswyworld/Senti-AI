"""
perception/vision/ - Image processing, OCR extraction, and Claude Vision inference.
"""
import os
import io
import base64
import logging
from typing import Any, Dict, Optional, Tuple

logger = logging.getLogger("perception.vision")

try:
    import pytesseract
    from PIL import Image
    HAS_TESSERACT = True
except ImportError:
    HAS_TESSERACT = False
    logger.warning("pytesseract or PIL not installed - local OCR is disabled")

try:
    import anthropic
    HAS_CLAUDE = True
except ImportError:
    HAS_CLAUDE = False
    logger.warning("anthropic not installed - Claude Vision is disabled")


class VisionError(Exception):
    pass


async def process_image(
    content: bytes,
    mime_type: str = "image/jpeg",
    filename: str = "image.jpg",
    prompt: Optional[str] = None,
    use_llm: bool = False,
    **kwargs
) -> Tuple[str, Dict[str, Any]]:
    """
    Processes an image, executes OCR (Tesseract), and/or Claude Vision models.
    Returns (extracted_text, metadata).
    """
    metadata: Dict[str, Any] = {"filename": filename, "mime_type": mime_type}
    ocr_text = ""
    confidence = 0.0

    # 1. Try local Tesseract OCR
    if HAS_TESSERACT:
        try:
            img = Image.open(io.BytesIO(content))
            ocr_text = pytesseract.image_to_string(img)
            
            # Try to get confidence score
            try:
                data = pytesseract.image_to_data(img, output_type=pytesseract.Output.DICT)
                confs = [c for c in data["conf"] if c != -1]
                confidence = sum(confs) / len(confs) if confs else 70.0
            except Exception:
                confidence = 70.0
                
            metadata["ocr_confidence"] = confidence
            metadata["width"] = img.width
            metadata["height"] = img.height
            metadata["format"] = img.format
        except Exception as e:
            logger.warning(f"Local OCR failed for {filename}: {e}")
            ocr_text = ""

    # 2. Try Claude Vision if requested or if local OCR failed/insufficient
    if (use_llm or prompt) and HAS_CLAUDE and os.getenv("ANTHROPIC_API_KEY"):
        try:
            client = anthropic.Anthropic(api_key=os.getenv("ANTHROPIC_API_KEY"))
            encoded_image = base64.b64encode(content).decode("utf-8")
            
            default_prompt = "Describe the contents of this image in detail, including any text present."
            model_prompt = prompt or default_prompt

            # Route supported media types
            resolved_mime = mime_type if mime_type in ("image/png", "image/jpeg", "image/gif", "image/webp") else "image/jpeg"

            response = client.messages.create(
                model="claude-3-5-sonnet-20241022",
                max_tokens=1000,
                messages=[
                    {
                        "role": "user",
                        "content": [
                            {
                                "type": "image",
                                "source": {
                                    "type": "base64",
                                    "media_type": resolved_mime,
                                    "data": encoded_image,
                                },
                            },
                            {
                                "type": "text",
                                "text": model_prompt
                            }
                        ],
                    }
                ],
            )
            
            # Combine or set text
            vision_text = response.content[0].text
            metadata["vision_api_used"] = True
            metadata["vision_prompt"] = model_prompt
            
            # If both OCR and Vision text are present, structure them
            if ocr_text:
                metadata["raw_ocr_text"] = ocr_text
            return vision_text, metadata
            
        except Exception as e:
            logger.error(f"Claude Vision API failed: {e}")
            if not ocr_text:
                raise VisionError(f"Vision processing failed: {e}") from e

    if not ocr_text:
        raise VisionError("No text could be extracted from image (OCR failed and LLM fallback was disabled/failed)")

    return ocr_text, metadata
