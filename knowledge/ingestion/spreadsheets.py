# knowledge/ingestion/spreadsheets.py
#
# Real CSV/XLSX ingestion. Each row becomes a fact statement in the
# output text (not a raw CSV dump) - a knowledge substrate needs
# sentence-shaped facts to embed/retrieve meaningfully, not a table blob
# an LLM has to re-parse structurally on every query.

import logging
import pandas as pd
from pathlib import Path
from .base import IngestionSource, IngestedDocument, IngestionError

logger = logging.getLogger("knowledge.ingestion.spreadsheets")


class SpreadsheetIngestionSource(IngestionSource):

    @property
    def media_type(self) -> str:
        return "spreadsheets"

    async def ingest(
        self, raw: bytes, filename: str = "spreadsheet", source_url: str = None,
        max_rows: int = 5000, **kwargs,
    ) -> list[IngestedDocument]:
        suffix = Path(filename).suffix.lower()
        import io
        try:
            if suffix == ".csv":
                df = pd.read_csv(io.BytesIO(raw))
            elif suffix in (".xlsx", ".xls"):
                df = pd.read_excel(io.BytesIO(raw))
            else:
                raise IngestionError(f"unsupported spreadsheet type '{suffix}' - .csv/.xlsx/.xls only")
        except IngestionError:
            raise
        except Exception as e:
            raise IngestionError(f"spreadsheet parse failed: {e}") from e

        if len(df) > max_rows:
            logger.warning(f"{filename}: {len(df)} rows exceeds max_rows={max_rows}, truncating")
            df = df.head(max_rows)

        # One document per sheet (not per row - a single-row document is
        # too fragmented to be a useful retrieval unit, and one giant
        # document with the whole sheet as one blob loses per-row
        # structure). Each row rendered as a "column: value" sentence,
        # rows joined by blank lines, so a downstream chunker
        # (models/senti_ml/training/generators or a RAG chunker) gets
        # genuinely separable units.
        row_texts = []
        for _, row in df.iterrows():
            parts = [f"{col}: {val}" for col, val in row.items() if pd.notna(val) and str(val).strip()]
            if parts:
                row_texts.append(". ".join(parts) + ".")

        full_text = "\n\n".join(row_texts)
        doc = IngestedDocument(
            text=full_text, source="spreadsheets", source_url=source_url,
            metadata={"filename": filename, "row_count": len(df), "columns": list(df.columns.astype(str))},
        )
        return [doc] if doc.is_valid() else []
