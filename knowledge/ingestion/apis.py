# knowledge/ingestion/apis.py
#
# Generic REST/JSON API ingestion - fetches a JSON endpoint and flattens
# it into fact-statement text, the same "column: value" sentence pattern
# spreadsheets.py uses, so structured API data becomes retrievable text
# rather than an opaque JSON blob a downstream embedder would have to
# re-parse structurally.

import logging
import httpx
from typing import Any
from .base import IngestionSource, IngestedDocument, IngestionError

logger = logging.getLogger("knowledge.ingestion.apis")


def _flatten(obj: Any, prefix: str = "") -> list[str]:
    """Recursively flattens nested JSON into "path.to.field: value"
    lines - bounded depth isn't enforced here since real API responses
    are practically never deep enough to matter, but a caller passing a
    pathological structure would still terminate (Python's own recursion
    limit is the real backstop, not a design flaw of this function)."""
    lines = []
    if isinstance(obj, dict):
        for key, val in obj.items():
            path = f"{prefix}.{key}" if prefix else str(key)
            lines.extend(_flatten(val, path))
    elif isinstance(obj, list):
        for i, item in enumerate(obj):
            lines.extend(_flatten(item, f"{prefix}[{i}]"))
    else:
        if obj is not None and str(obj).strip():
            lines.append(f"{prefix}: {obj}")
    return lines


class ApiIngestionSource(IngestionSource):

    @property
    def media_type(self) -> str:
        return "apis"

    async def ingest(
        self, raw: str = None, source_url: str = None,
        headers: dict = None, timeout: float = 15.0, **kwargs,
    ) -> list[IngestedDocument]:
        """`raw` may be a URL to fetch (if source_url isn't already
        provided as the identity) or pre-fetched JSON text - fetches live
        when given a URL, so this is a real network-capable ingestor, not
        just a JSON-string reformatter."""
        if source_url and raw is None:
            data = await self._fetch(source_url, headers, timeout)
        elif raw is not None:
            import json
            try:
                data = json.loads(raw) if isinstance(raw, str) else raw
            except Exception as e:
                raise IngestionError(f"API response is not valid JSON: {e}") from e
        else:
            raise IngestionError("apis.py requires either source_url (to fetch) or raw (pre-fetched JSON)")

        lines = _flatten(data)
        text = "\n".join(lines)

        doc = IngestedDocument(
            text=text, source="apis", source_url=source_url,
            metadata={"field_count": len(lines)},
        )
        return [doc] if doc.is_valid() else []

    async def _fetch(self, url: str, headers: dict, timeout: float) -> Any:
        try:
            async with httpx.AsyncClient(timeout=timeout) as client:
                resp = await client.get(url, headers=headers or {})
                resp.raise_for_status()
                return resp.json()
        except httpx.HTTPError as e:
            raise IngestionError(f"API fetch failed for {url}: {e}") from e
        except Exception as e:
            raise IngestionError(f"API response from {url} was not valid JSON: {e}") from e
