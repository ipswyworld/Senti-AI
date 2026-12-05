"""
R-9: the Concept Registry.

Until now, concepts were bare strings inside ``FormulaMeta`` ("GrossSalaryKES",
"excise_duty.price"). The language step L (R-10) can only resolve a user phrase
to a concept if each concept carries the words people actually use for it.
This module gives every concept:

  * ``gloss``      one-sentence definition (also what an explanation cites)
  * ``synonyms``   phrases that name the concept ("take home pay")
  * ``cue_words``  single words that hint at it without naming it ("salary")
  * ``unit``       "KES", "pct", "months", ... (lets L refuse a unit mismatch)
  * ``category``   "Payroll", "Tax", "Loan", "FinancialState"

The seed data lives in ``data/concepts.json`` (checked in, JSON so it needs
no extra dependency) and covers every concept the planner can currently
produce or consume: the hand-verified shared concepts, the Financial State
concepts, and the formula-scoped concepts of the auto-tagged Tax and Loan
categories. ``tests/test_concept_registry.py`` fails if the planner gains a
concept the registry does not know, so the two cannot drift apart silently.

Determinism and "never guess":

  * All lookups are exact matches on normalized tokens (lowercased, split on
    non-alphanumerics, a trailing plural "s" stripped). There is no fuzzy or
    nearest-match path anywhere in this module.
  * An unknown id or phrase yields ``None`` from ``get`` / ``by_synonym``, or
    ``UnknownConceptError`` from ``require``. It is never coerced to a
    "closest" concept.
  * Iteration and multi-result lookups are ordered by concept id, so the same
    file always produces the same behaviour.
  * A synonym phrase may belong to at most one concept; loading a file that
    violates this raises ``ConceptRegistryError`` instead of picking a winner.
    (Cue words may be shared: shared cues are exactly the ambiguity L's
    tie-break logic exists to handle.)
"""

from __future__ import annotations

import json
import re
from dataclasses import dataclass, field
from functools import lru_cache
from pathlib import Path
from typing import Dict, Iterable, Iterator, List, Optional, Tuple

DEFAULT_CONCEPTS_PATH = Path(__file__).resolve().parent / "data" / "concepts.json"
SCHEMA_VERSION = 1

_WORD = re.compile(r"[a-z0-9]+")


class ConceptRegistryError(ValueError):
    """The concept data is malformed or internally inconsistent."""


class UnknownConceptError(KeyError):
    """A concept id that is not in the registry (raised only by ``require``)."""


def _stem(word: str) -> str:
    # Deliberately tiny: only a plural "s". Applied identically to registry
    # data and to user text, so both sides always agree.
    if len(word) > 3 and word.endswith("s") and not word.endswith("ss"):
        return word[:-1]
    return word


def normalize_tokens(text: str) -> Tuple[str, ...]:
    """Lowercase, split on non-alphanumerics, strip a plural "s"."""
    return tuple(_stem(w) for w in _WORD.findall(text.lower()))


def _clean_list(name: str, cid: str, values, allow_empty: bool = False) -> Tuple[str, ...]:
    if isinstance(values, str) or not isinstance(values, (list, tuple)):
        raise ConceptRegistryError(f"concept '{cid}': {name} must be a list of strings")
    if not values and not allow_empty:
        raise ConceptRegistryError(f"concept '{cid}': {name} must not be empty")
    out: List[str] = []
    seen = set()
    for v in values:
        if not isinstance(v, str) or not normalize_tokens(v):
            raise ConceptRegistryError(f"concept '{cid}': {name} entries must be non-empty text, got {v!r}")
        key = normalize_tokens(v)
        if key in seen:
            raise ConceptRegistryError(f"concept '{cid}': duplicate {name} entry {v!r}")
        seen.add(key)
        out.append(v)
    return tuple(out)


@dataclass(frozen=True)
class Concept:
    id: str
    gloss: str
    synonyms: Tuple[str, ...]
    cue_words: Tuple[str, ...]
    unit: Optional[str] = None
    category: Optional[str] = None
    # Derived, normalized forms used by matchers (not part of equality/repr).
    synonym_tokens: Tuple[Tuple[str, ...], ...] = field(init=False, compare=False, repr=False, default=())
    cue_stems: frozenset = field(init=False, compare=False, repr=False, default=frozenset())

    def __post_init__(self) -> None:
        if not isinstance(self.id, str) or not self.id.strip():
            raise ConceptRegistryError("concept id must be a non-empty string")
        if not isinstance(self.gloss, str) or not self.gloss.strip():
            raise ConceptRegistryError(f"concept '{self.id}': gloss must be non-empty text")
        for attr in ("unit", "category"):
            v = getattr(self, attr)
            if v is not None and (not isinstance(v, str) or not v.strip()):
                raise ConceptRegistryError(f"concept '{self.id}': {attr} must be non-empty text or null")
        syn = _clean_list("synonyms", self.id, self.synonyms)
        cues = _clean_list("cue_words", self.id, self.cue_words)
        for c in cues:
            if len(normalize_tokens(c)) != 1:
                raise ConceptRegistryError(f"concept '{self.id}': cue word {c!r} must be a single word")
        object.__setattr__(self, "synonyms", syn)
        object.__setattr__(self, "cue_words", cues)
        object.__setattr__(self, "synonym_tokens", tuple(normalize_tokens(s) for s in syn))
        object.__setattr__(self, "cue_stems", frozenset(normalize_tokens(c)[0] for c in cues))

    def to_dict(self) -> Dict[str, object]:
        return {"id": self.id, "category": self.category, "unit": self.unit, "gloss": self.gloss,
                "synonyms": list(self.synonyms), "cue_words": list(self.cue_words)}

    @classmethod
    def from_dict(cls, data: Dict[str, object]) -> "Concept":
        allowed = {"id", "category", "unit", "gloss", "synonyms", "cue_words"}
        if not isinstance(data, dict):
            raise ConceptRegistryError("each concept must be an object")
        unknown = sorted(set(data) - allowed)
        missing = sorted({"id", "gloss", "synonyms", "cue_words"} - set(data))
        if unknown:
            raise ConceptRegistryError(f"concept {data.get('id')!r}: unknown keys {unknown}")
        if missing:
            raise ConceptRegistryError(f"concept {data.get('id')!r}: missing keys {missing}")
        return cls(id=data["id"], gloss=data["gloss"], synonyms=tuple(data["synonyms"]) if isinstance(data["synonyms"], list) else data["synonyms"],
                   cue_words=tuple(data["cue_words"]) if isinstance(data["cue_words"], list) else data["cue_words"],
                   unit=data.get("unit"), category=data.get("category"))


class ConceptRegistry:
    """Immutable-after-construction lookup over a set of Concepts."""

    def __init__(self, concepts: Iterable[Concept]) -> None:
        by_id: Dict[str, Concept] = {}
        by_syn: Dict[Tuple[str, ...], str] = {}
        by_cue: Dict[str, List[str]] = {}
        for c in concepts:
            if c.id in by_id:
                raise ConceptRegistryError(f"duplicate concept id '{c.id}'")
            by_id[c.id] = c
        for cid in sorted(by_id):
            c = by_id[cid]
            for toks in c.synonym_tokens:
                owner = by_syn.get(toks)
                if owner is not None and owner != cid:
                    raise ConceptRegistryError(
                        f"synonym {' '.join(toks)!r} claimed by both '{owner}' and '{cid}'"
                    )
                by_syn[toks] = cid
            for stem in sorted(c.cue_stems):
                by_cue.setdefault(stem, []).append(cid)
        self._by_id = {cid: by_id[cid] for cid in sorted(by_id)}
        self._by_syn = by_syn
        self._by_cue = {k: tuple(v) for k, v in by_cue.items()}

    # -- loading ------------------------------------------------------------

    @classmethod
    def from_dict(cls, data: Dict[str, object]) -> "ConceptRegistry":
        if not isinstance(data, dict) or set(data) != {"schema_version", "concepts"}:
            raise ConceptRegistryError("registry file must be an object with exactly 'schema_version' and 'concepts'")
        if data["schema_version"] != SCHEMA_VERSION:
            raise ConceptRegistryError(f"unsupported schema_version {data['schema_version']!r}")
        rows = data["concepts"]
        if not isinstance(rows, list):
            raise ConceptRegistryError("'concepts' must be a list")
        return cls(Concept.from_dict(r) for r in rows)

    @classmethod
    def from_json_file(cls, path: Path = DEFAULT_CONCEPTS_PATH) -> "ConceptRegistry":
        try:
            with open(path, "r", encoding="utf-8") as fh:
                data = json.load(fh)
        except json.JSONDecodeError as exc:
            raise ConceptRegistryError(f"{path}: invalid JSON: {exc}") from None
        return cls.from_dict(data)

    def to_dict(self) -> Dict[str, object]:
        return {"schema_version": SCHEMA_VERSION, "concepts": [c.to_dict() for c in self]}

    # -- lookups (exact only; unknown -> None / UnknownConceptError) --------

    def get(self, concept_id: str) -> Optional[Concept]:
        return self._by_id.get(concept_id)

    def require(self, concept_id: str) -> Concept:
        try:
            return self._by_id[concept_id]
        except KeyError:
            raise UnknownConceptError(concept_id) from None

    def by_synonym(self, phrase: str) -> Optional[Concept]:
        """The concept that owns exactly this phrase (after normalization), or None."""
        toks = normalize_tokens(phrase) if isinstance(phrase, str) else ()
        cid = self._by_syn.get(toks) if toks else None
        return self._by_id[cid] if cid is not None else None

    def by_cue(self, word: str) -> Tuple[Concept, ...]:
        """Every concept listing this cue word, ordered by id (empty if none)."""
        toks = normalize_tokens(word) if isinstance(word, str) else ()
        if len(toks) != 1:
            return ()
        return tuple(self._by_id[cid] for cid in self._by_cue.get(toks[0], ()))

    def ids(self) -> Tuple[str, ...]:
        return tuple(self._by_id)

    def __contains__(self, concept_id: object) -> bool:
        return concept_id in self._by_id

    def __len__(self) -> int:
        return len(self._by_id)

    def __iter__(self) -> Iterator[Concept]:
        return iter(self._by_id.values())


@lru_cache(maxsize=1)
def default_registry() -> ConceptRegistry:
    """The checked-in seed registry (loaded once per process)."""
    return ConceptRegistry.from_json_file(DEFAULT_CONCEPTS_PATH)
