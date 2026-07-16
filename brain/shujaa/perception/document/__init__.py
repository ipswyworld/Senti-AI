"""
perception/document/ - Parsers for various document formats: PDF, DOCX, CSV, spreadsheets.
"""
import io
import logging
from pathlib import Path
from typing import Any, Dict, Tuple

logger = logging.getLogger("perception.document")

# Optional imports for graceful degradation
try:
    import pdfplumber
    HAS_PDFPLUMBER = True
except ImportError:
    HAS_PDFPLUMBER = False
    logger.warning("pdfplumber not installed - PDF parsing will fail")

try:
    import docx as python_docx
    HAS_DOCX = True
except ImportError:
    HAS_DOCX = False
    logger.warning("python-docx not installed - DOCX parsing will fail")

try:
    import pandas as pd
    HAS_PANDAS = True
except ImportError:
    HAS_PANDAS = False
    logger.warning("pandas not installed - Spreadsheet/CSV parsing will fail")


class DocumentParserError(Exception):
    pass


async def parse_document(
    content: bytes,
    filename: str,
    mime_type: str = "",
    **kwargs
) -> Tuple[str, Dict[str, Any]]:
    """
    Parses a document (PDF, DOCX, CSV, Excel, TXT) and returns (extracted_text, metadata).
    """
    suffix = Path(filename).suffix.lower()
    
    if suffix == ".pdf" or "pdf" in mime_type:
        text = _parse_pdf(content)
        metadata = {"type": "pdf", "filename": filename, "size": len(content)}
    elif suffix == ".docx" or "officedocument.wordprocessingml" in mime_type:
        text = _parse_docx(content)
        metadata = {"type": "docx", "filename": filename, "size": len(content)}
    elif suffix in (".csv", ".xlsx", ".xls") or "csv" in mime_type or "excel" in mime_type or "officedocument.spreadsheetml" in mime_type:
        text, metadata = _parse_spreadsheet(content, filename, suffix)
    elif suffix in (".txt", ".json", ".md", ".xml", ".yaml", ".yml") or "text/" in mime_type:
        text = content.decode("utf-8", errors="ignore")
        metadata = {"type": "text", "filename": filename, "size": len(content)}
    else:
        # Fallback to text decoding
        try:
            text = content.decode("utf-8")
            metadata = {"type": "plain_text_fallback", "filename": filename, "size": len(content)}
        except Exception:
            raise DocumentParserError(
                f"Unsupported document type: suffix='{suffix}', mime='{mime_type}'"
            )
            
    return text.strip(), metadata


def _parse_pdf(content: bytes) -> str:
    if not HAS_PDFPLUMBER:
        raise DocumentParserError("pdfplumber not installed - cannot parse PDF")
    pages_text = []
    try:
        with pdfplumber.open(io.BytesIO(content)) as pdf:
            for page in pdf.pages:
                text = page.extract_text()
                if text:
                    pages_text.append(text)
    except Exception as e:
        raise DocumentParserError(f"PDF extraction failed: {e}") from e
    return "\n\n".join(pages_text)


def _parse_docx(content: bytes) -> str:
    if not HAS_DOCX:
        raise DocumentParserError("python-docx not installed - cannot parse DOCX")
    try:
        document = python_docx.Document(io.BytesIO(content))
        paragraphs = [p.text for p in document.paragraphs if p.text.strip()]
        for table in document.tables:
            for row in table.rows:
                row_text = " | ".join(cell.text for cell in row.cells if cell.text.strip())
                if row_text:
                    paragraphs.append(row_text)
        return "\n\n".join(paragraphs)
    except Exception as e:
        raise DocumentParserError(f"DOCX extraction failed: {e}") from e


def _parse_spreadsheet(content: bytes, filename: str, suffix: str) -> Tuple[str, Dict[str, Any]]:
    if not HAS_PANDAS:
        raise DocumentParserError("pandas not installed - cannot parse spreadsheet")
    try:
        if suffix == ".csv":
            df = pd.read_csv(io.BytesIO(content))
        else:
            df = pd.read_excel(io.BytesIO(content))
    except Exception as e:
        raise DocumentParserError(f"Spreadsheet parse failed: {e}") from e

    row_texts = []
    for _, row in df.iterrows():
        parts = [f"{col}: {val}" for col, val in row.items() if pd.notna(val) and str(val).strip()]
        if parts:
            row_texts.append(". ".join(parts) + ".")

    full_text = "\n\n".join(row_texts)
    metadata = {
        "type": "spreadsheet",
        "filename": filename,
        "row_count": len(df),
        "columns": list(df.columns.astype(str))
    }
    return full_text, metadata
