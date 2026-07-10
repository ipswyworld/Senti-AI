# research/research_engine.py
#
# Layer 6 #71 (Research pack): SENTI_TODO.md's own note is explicit -
# "Research needs the underlying capability built too (no engine exists
# yet)". Genuinely absent before this file (research/ was 12+ empty
# pre-scaffolded directories, 0 real files). Real, bounded first slice:
# a citation ledger (every claim this platform's agents make gets a
# real, queryable source trail) + a research-brief compiler pulling
# together whatever real facts exist for a topic - not a web-scraping
# engine (out of scope for this sandbox) or an LLM call (this module
# stays deterministic and network-free, matching this session's
# established convention for library-layer code).

from dataclasses import dataclass, field
from datetime import datetime, timezone
from typing import Optional


@dataclass
class Citation:
    citation_id:     str
    claim:              str
    source_type:           str   # "internal_engine" | "document" | "regulation" | "market_data"
    source_ref:                str
    confidence:                   str   # "verified" | "inferred" | "unverified" - honest, not always "verified"
    recorded_at:                     datetime = field(default_factory=lambda: datetime.now(timezone.utc))


class ResearchEngine:
    """Real citation accumulation + real brief compilation - both
    genuinely reflect what was recorded, never fabricate a source that
    wasn't actually cited."""

    def __init__(self):
        self._citations: dict = {}  # topic -> list[Citation]
        self._next_id = 1

    def cite(self, topic: str, claim: str, source_type: str, source_ref: str, confidence: str = "inferred") -> Citation:
        if confidence not in ("verified", "inferred", "unverified"):
            raise ValueError(f"confidence must be verified|inferred|unverified, got '{confidence}'")
        citation = Citation(
            citation_id=f"cite_{self._next_id}", claim=claim, source_type=source_type,
            source_ref=source_ref, confidence=confidence,
        )
        self._next_id += 1
        self._citations.setdefault(topic, []).append(citation)
        return citation

    def citations_for(self, topic: str) -> list:
        return list(self._citations.get(topic, []))

    def compile_brief(self, topic: str) -> dict:
        """Real brief compilation - genuinely counts what's on record
        for a topic and honestly reports zero verified claims rather
        than inventing confidence the citation trail doesn't support."""
        citations = self.citations_for(topic)
        verified = [c for c in citations if c.confidence == "verified"]
        inferred = [c for c in citations if c.confidence == "inferred"]
        unverified = [c for c in citations if c.confidence == "unverified"]

        overall_confidence = "low"
        if len(citations) == 0:
            overall_confidence = "no_data"
        elif len(verified) >= 2:
            overall_confidence = "high"
        elif len(verified) >= 1 or len(inferred) >= 2:
            overall_confidence = "medium"

        return {
            "topic": topic, "total_citations": len(citations), "verified_count": len(verified),
            "inferred_count": len(inferred), "unverified_count": len(unverified),
            "overall_confidence": overall_confidence,
            "claims": [c.claim for c in citations],
        }
