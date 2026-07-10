# knowledge/ingestion/documents.py
#
# Real PDF/DOCX text extraction. Distinct from
# models/senti_ml/business/ocr_engine.py (which is a bookkeeping-specific
# pipeline requiring a DB pool and doing structured invoice/receipt field
# extraction) - this is general-purpose "get the text out of this
# document" for the Knowledge/RAG substrate, with no DB dependency.

import logging
from pathlib import Path
from .base import IngestionSource, IngestedDocument, IngestionError

logger = logging.getLogger("knowledge.ingestion.documents")

try:
    import pdfplumber
    HAS_PDFPLUMBER = True
except ImportError:
    HAS_PDFPLUMBER = False
    logger.warning("pdfplumber not installed - PDF ingestion will raise IngestionError")

try:
    import docx as python_docx
    HAS_DOCX = True
except ImportError:
    HAS_DOCX = False
    logger.warning("python-docx not installed - DOCX ingestion will raise IngestionError")


class DocumentIngestionSource(IngestionSource):
    """Handles .pdf and .docx. Plain .txt is handled by the caller
    directly (it needs no parsing) rather than routed through here."""

    @property
    def media_type(self) -> str:
        return "documents"

    async def ingest(self, raw: bytes, filename: str = "document", source_url: str = None, **kwargs) -> list[IngestedDocument]:
        suffix = Path(filename).suffix.lower()
        if suffix == ".pdf":
            text = self._extract_pdf(raw)
        elif suffix == ".docx":
            text = self._extract_docx(raw)
        else:
            raise IngestionError(f"unsupported document type '{suffix}' - documents.py handles .pdf/.docx only")

        doc = IngestedDocument(
            text=text, source="documents", source_url=source_url,
            metadata={"filename": filename, "suffix": suffix},
        )
        return [doc] if doc.is_valid() else []

    def _extract_pdf(self, raw: bytes) -> str:
        if not HAS_PDFPLUMBER:
            raise IngestionError("pdfplumber not installed - cannot extract PDF text")
        import io
        pages_text = []
        try:
            with pdfplumber.open(io.BytesIO(raw)) as pdf:
                for page in pdf.pages:
                    text = page.extract_text()
                    if text:
                        pages_text.append(text)
        except Exception as e:
            raise IngestionError(f"PDF extraction failed: {e}") from e
        return "\n\n".join(pages_text)

    def _extract_docx(self, raw: bytes) -> str:
        if not HAS_DOCX:
            raise IngestionError("python-docx not installed - cannot extract DOCX text")
        import io
        try:
            document = python_docx.Document(io.BytesIO(raw))
            paragraphs = [p.text for p in document.paragraphs if p.text.strip()]
            # Tables carry real content in many real-world documents
            # (financial statements, comparison tables) - skipping them
            # would silently drop meaningful text, so they're flattened
            # into the output too, not just paragraph text.
            for table in document.tables:
                for row in table.rows:
                    row_text = " | ".join(cell.text for cell in row.cells if cell.text.strip())
                    if row_text:
                        paragraphs.append(row_text)
            return "\n\n".join(paragraphs)
        except Exception as e:
            raise IngestionError(f"DOCX extraction failed: {e}") from e
