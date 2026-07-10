"""
knowledge/ingestion/base.py

Shared contract for the Knowledge ingestion pipelines (SENTI_TODO.md
Track 2 [Data/Analytics] #3: "only OCR (partial) exists today"). Mirrors
the pattern models/senti_ml/markets/sources/base.py already established
for market data sources - one abstract base, one normalized output
record, per-media-type adapters underneath - rather than inventing a
different shape for this second ingestion problem.

`IngestedDocument` is deliberately compatible with the training pipeline's
own scraped-document schema (models/senti_ml/training/build_dataset.py's
load_scraped_docs expects text/source/language/domain/quality_score) so
anything ingested here can also feed the training corpus without a
separate conversion step - one ingested-document shape serving both the
Knowledge Graph/RAG substrate and the training pipeline.
"""
from abc import ABC, abstractmethod
from dataclasses import dataclass, field
from datetime import datetime, timezone
from typing import Optional


@dataclass
class IngestedDocument:
    text:          str
    source:        str                     # which ingestion adapter produced this
    source_url:    Optional[str] = None
    language:      str           = "en"
    domain:        str           = "general"
    quality_score: float         = 0.8
    ingested_at:   datetime      = field(default_factory=lambda: datetime.now(timezone.utc))
    metadata:      dict          = field(default_factory=dict)

    def is_valid(self) -> bool:
        """Same floor build_dataset.py's own load_scraped_docs applies
        (minimum 200 characters) - checked at the ingestion boundary so a
        near-empty document doesn't silently propagate downstream."""
        return len(self.text.strip()) >= 200


class IngestionError(Exception):
    pass


class IngestionSource(ABC):
    """Abstract base every media-type adapter implements."""

    @property
    @abstractmethod
    def media_type(self) -> str: ...

    @abstractmethod
    async def ingest(self, raw: bytes | str, **kwargs) -> list[IngestedDocument]:
        """Parse raw content into zero or more normalized documents.
        Never raises for a malformed individual item within a batch input
        (e.g. one bad row in a spreadsheet) - collects what it can and
        reports problems via logging, matching load_scraped_docs' own
        "skip and continue" resilience rather than one bad record aborting
        an entire ingestion run."""
        ...
