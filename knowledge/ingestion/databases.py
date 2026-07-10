# knowledge/ingestion/databases.py
#
# Generic SQL-query-to-knowledge ingestion via asyncpg (the same driver
# models/senti_ml/business/ocr_engine.py and every other Postgres-backed
# module in this codebase already uses - no new DB dependency). Takes a
# caller-supplied read-only query, not a table name, so the caller
# controls exactly what's exposed rather than this module needing its own
# access-control logic layered on top of whatever the connection already
# has permission to see.

import logging
import asyncpg
from .base import IngestionSource, IngestedDocument, IngestionError

logger = logging.getLogger("knowledge.ingestion.databases")


class DatabaseIngestionSource(IngestionSource):
    """Caller provides an already-open asyncpg connection/pool - this
    module never manages credentials or opens its own connection, the
    same "caller owns the connection" boundary
    models/senti_ml/business/*.py's asyncpg-based modules already keep."""

    @property
    def media_type(self) -> str:
        return "databases"

    async def ingest(
        self, raw: str, connection: asyncpg.Connection | asyncpg.Pool,
        source_url: str = None, max_rows: int = 5000, **kwargs,
    ) -> list[IngestedDocument]:
        """`raw` is the SQL query text to execute. Deliberately does not
        attempt to sanitize/validate the query itself (that's the
        caller's responsibility, matching how this codebase's other
        asyncpg call sites trust their own constructed queries) - this
        module's job is turning rows into knowledge text, not being a
        second layer of SQL injection defense."""
        if not raw or not raw.strip():
            raise IngestionError("databases.py requires a non-empty SQL query in `raw`")

        try:
            rows = await connection.fetch(raw)
        except Exception as e:
            raise IngestionError(f"database query failed: {e}") from e

        if len(rows) > max_rows:
            logger.warning(f"query returned {len(rows)} rows, exceeding max_rows={max_rows}, truncating")
            rows = rows[:max_rows]

        # Same "column: value" fact-sentence pattern as spreadsheets.py
        # and apis.py - one consistent shape across every structured-data
        # ingestion source in this package, so a downstream chunker/
        # embedder doesn't need per-source-type special-casing.
        row_texts = []
        for row in rows:
            row_dict = dict(row)
            parts = [f"{col}: {val}" for col, val in row_dict.items() if val is not None and str(val).strip()]
            if parts:
                row_texts.append(". ".join(parts) + ".")

        text = "\n\n".join(row_texts)
        doc = IngestedDocument(
            text=text, source="databases", source_url=source_url,
            metadata={"row_count": len(rows), "query": raw[:500]},  # truncate long queries in metadata
        )
        return [doc] if doc.is_valid() else []
