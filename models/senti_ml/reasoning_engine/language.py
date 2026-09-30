"""
R-10 (deterministic part): the language-understanding step L.

    L : (x, Sigma) -> Facts_given

L reads the user's text ``x`` and emits R-6 ``Fact`` objects for the numbers
the user stated. This module implements ONLY the closed-vocabulary,
lexical matcher. There is no LLM, no network and no embedding similarity
here (embedding-based matching, as the design doc sketches for tier 1, is
out of scope and can later replace ``_score_context`` without changing the
public types).

DECISION (recorded per MASTER_WORK_QUEUE R-10's open question): a
user-stated number that matches no concept is DISCARDED AND REPORTED, never
guessed. It appears in ``LResult.discarded`` with the reason and, where
relevant, the candidate concepts, so a caller can ask the user "what is
100,000?" or fall back to Financial State (M). The same holds for a number
whose best candidates tie, whose unit contradicts the concept's unit, or that
conflicts with another number for the same concept. Emitting a wrong fact is
worse than emitting none, because D would compute confidently on it.

Closed vocabulary: the only concept ids this module can emit are those in the
``ConceptRegistry`` it is given. It cannot invent one.

How a number is matched
-----------------------
1. Numbers are found with a fixed pattern: 100,000 / 100000 / 1.5 million /
   100k / 14% / KES 500,000 / Ksh500000. Only k, mn, bn and the words
   thousand/million/billion scale a number ("m" is NOT read as million: it is
   too easily "months" or "minutes").
2. Each number gets a *leading* context (words before it, back to the
   previous clause boundary: and/but/then/with/while/plus, a comma, or
   sentence punctuation; at most 8 words) and a *trailing* context (up to 4
   words after it, up to the next boundary). Words are lowercased with a
   plural "s" stripped (same normalization as the registry).
3. A unit hint is read from the number itself: "%"/"percent" -> pct; a KES/
   Ksh/shillings marker -> KES; a following month/year/day/litre/ton word ->
   that unit. The hint is a veto and a tie-breaker, never a re-router: among
   equally good candidates, those with the wrong unit are dropped (the match
   is then tier 2, since it needed help); but if the BEST candidate has the
   wrong unit the number is discarded, not handed to a weaker candidate.
   (14% therefore can never become a KES amount, and "heloc rate of 14%"
   is not quietly reassigned to the generic interest rate.)
4. Scoring, per candidate concept:
     phrase evidence : a synonym phrase found contiguously in the leading
                       context (weight 1.0) or trailing context (weight 0.7)
     cue evidence    : cue words present, summed by the same weights, halved,
                       capped at 1.0
   The design doc's three tiers, made lexical:
     tier 1  exactly one concept has the best synonym-phrase evidence
             (longer phrase wins among equal weights): accept,
             confidence = weight * (0.9 + 0.1 * cue_evidence)
     tier 2  several concepts tie on phrase evidence and cue words break the
             tie strictly: accept at 0.8 x the tier-1 confidence (it needed
             help)
     tier 3  still tied: unresolved (reported as AMBIGUOUS)
   With no phrase evidence at all, cue words alone are accepted only when one
   concept has strictly the most cue evidence and that evidence is at least
   two leading cue words (confidence = 0.6 * cue evidence). A single generic
   cue such as "rate" is deliberately not enough ("the rate of VAT is 16%"
   must not become an interest rate); otherwise the number is unresolved
   (NO_MATCH / AMBIGUOUS).
5. Two numbers resolving to the same concept: equal values are de-duplicated
   (the repeat is reported as DUPLICATE); different values discard BOTH
   (CONFLICTING_VALUES) because L cannot know which the user meant.

Determinism: pure function of (text, registry, time, source). The time is an
explicit argument, never the wall clock (the doc's "no implicit now" rule).
"""

from __future__ import annotations

import re
from dataclasses import dataclass
from datetime import date, datetime
from enum import Enum
from typing import Dict, List, Optional, Sequence, Tuple, Union

from .concept_registry import Concept, ConceptRegistry, normalize_tokens
from .facts import Fact, FactStatus, FactValidationError

# --- tunables (documented above; module constants so tests can pin them) -----
LEADING_WEIGHT = 1.0
TRAILING_WEIGHT = 0.7
MAX_LEADING_WORDS = 8
MAX_TRAILING_WORDS = 4
TIER2_DISCOUNT = 0.8
CUE_ONLY_MIN_EVIDENCE = 1.0
CUE_ONLY_SCALE = 0.6
MIN_ACCEPT_CONFIDENCE = 0.3
_EPS = 1e-9

_BOUNDARY_WORDS = frozenset({"and", "but", "then", "with", "while", "plus", "also", "because"})
_MULTIPLIERS = {"k": 1e3, "thousand": 1e3, "mn": 1e6, "million": 1e6, "bn": 1e9, "billion": 1e9}

_UNIT_WORDS = {
    "kes": "KES", "ksh": "KES", "kshs": "KES", "sh": "KES", "shs": "KES",
    "shilling": "KES", "shillings": "KES",
    "month": "months", "year": "years", "yr": "years", "day": "days",
    "litre": "litres", "liter": "litres", "ton": "tons", "tonne": "tons",
}

_NUMBER_RE = re.compile(
    r"""(?<![\w.])
        (?P<cur>(?:kes|ksh|kshs|shs|sh)\.?\s*)?
        (?P<num>\d{1,3}(?:,\d{3})+(?:\.\d+)?|\d+(?:\.\d+)?)
        (?:(?P<mult>k|mn|bn)(?![a-z])|\s*(?P<multw>thousand|million|billion)(?![a-z]))?
        (?:\s*(?P<pct>%|percent(?![a-z])|per\s*cent(?![a-z])))?
    """,
    re.IGNORECASE | re.VERBOSE,
)
_TOKEN_RE = re.compile(r"[A-Za-z0-9']+|[,;.:?!\n]")


class DiscardReason(str, Enum):
    NO_MATCH = "no_match"                       # no concept fits this number
    AMBIGUOUS = "ambiguous"                     # candidates tied; refused to pick one
    CONFLICTING_VALUES = "conflicting_values"   # same concept, different numbers
    DUPLICATE = "duplicate"                     # same concept, same number, repeated


@dataclass(frozen=True)
class ConceptMatch:
    """Outcome of matching one context against the registry."""
    concept_id: Optional[str]              # None when unresolved
    confidence: float                      # 0.0 when unresolved
    tier: int                              # 1 or 2 when matched (cue-only counts as 1); 0 when unresolved
    reason: Optional[DiscardReason]        # set iff unresolved
    candidates: Tuple[str, ...] = ()       # tied / considered ids, sorted


@dataclass(frozen=True)
class DiscardedNumber:
    text: str                              # the exact span of the user's text
    value: float
    start: int
    end: int
    reason: DiscardReason
    candidates: Tuple[str, ...] = ()
    detail: str = ""


@dataclass(frozen=True)
class LResult:
    facts: Tuple[Fact, ...]                # GIVEN facts, in text order
    discarded: Tuple[DiscardedNumber, ...] # every number that did not become a fact, in text order


@dataclass(frozen=True)
class _Number:
    start: int
    end: int
    raw: str
    value: float
    unit_hint: Optional[str]
    leading: Tuple[str, ...]
    trailing: Tuple[str, ...]


# --------------------------------------------------------------------------
# context extraction
# --------------------------------------------------------------------------

def _split_boundary(tokens: Sequence[str]) -> Tuple[List[str], List[str], bool]:
    """(before first boundary, after last boundary, saw_boundary) of the raw
    tokens lying between two numbers. Punctuation tokens are boundaries."""
    idx = [i for i, t in enumerate(tokens) if t in _BOUNDARY_WORDS or not re.match(r"[a-z0-9']", t)]
    if not idx:
        return list(tokens), list(tokens), False
    return list(tokens[: idx[0]]), list(tokens[idx[-1] + 1:]), True


def _words(tokens: Sequence[str]) -> List[str]:
    out: List[str] = []
    for t in tokens:
        out.extend(normalize_tokens(t))
    return out


def _find_numbers(text: str) -> List[_Number]:
    matches = list(_NUMBER_RE.finditer(text))
    between: List[List[str]] = []
    prev_end = 0
    for m in matches + [None]:
        seg_end = m.start() if m is not None else len(text)
        between.append([t.lower() for t in _TOKEN_RE.findall(text[prev_end:seg_end])])
        if m is not None:
            prev_end = m.end()

    numbers: List[_Number] = []
    for i, m in enumerate(matches):
        before_tokens = between[i]      # slice before this number
        after_tokens = between[i + 1]   # slice after this number
        _, leading_raw, _ = _split_boundary(before_tokens)
        trailing_raw, _, _ = _split_boundary(after_tokens)
        leading = _words(leading_raw)[-MAX_LEADING_WORDS:]
        trailing = _words(trailing_raw)[:MAX_TRAILING_WORDS]

        value = float(m.group("num").replace(",", ""))
        mult = (m.group("mult") or m.group("multw") or "").lower()
        if mult:
            value *= _MULTIPLIERS[mult]

        hint: Optional[str] = None
        if m.group("pct"):
            hint = "pct"
        elif m.group("cur"):
            hint = "KES"
        else:
            stems = normalize_tokens(after_tokens[0]) if after_tokens else ()
            first = stems[0] if stems else None
            hint = _UNIT_WORDS.get(first) if first else None

        numbers.append(_Number(m.start(), m.end(), m.group(0).strip(), value, hint,
                               tuple(leading), tuple(trailing)))
    return numbers


# --------------------------------------------------------------------------
# scoring
# --------------------------------------------------------------------------

def _contains(seq: Sequence[str], sub: Sequence[str]) -> bool:
    n = len(sub)
    return n > 0 and any(tuple(seq[i:i + n]) == tuple(sub) for i in range(len(seq) - n + 1))


def _evidence(concept: Concept, regions: Sequence[Tuple[Sequence[str], float]]):
    """(phrase_key, cue_evidence): phrase_key is (weight, length) of the best
    synonym hit or None; cue_evidence in [0, 1]."""
    best: Optional[Tuple[float, int]] = None
    for syn in concept.synonym_tokens:
        for toks, w in regions:
            if _contains(toks, syn):
                key = (w, len(syn))
                if best is None or key > best:
                    best = key
    cue_sum = 0.0
    for stem in concept.cue_stems:
        cue_sum += max((w for toks, w in regions if stem in toks), default=0.0)
    return best, min(1.0, cue_sum / 2.0)


def _score_context(
    leading: Sequence[str],
    trailing: Sequence[str],
    registry: ConceptRegistry,
    unit_hint: Optional[str] = None,
) -> ConceptMatch:
    regions = [(tuple(leading), LEADING_WEIGHT), (tuple(trailing), TRAILING_WEIGHT)]
    scored: List[Tuple[Concept, Optional[Tuple[float, int]], float]] = []
    for concept in registry:                      # registry order is sorted by id: deterministic
        phrase, cue_ev = _evidence(concept, regions)
        if phrase is not None or cue_ev > 0.0:
            scored.append((concept, phrase, cue_ev))

    if not scored:
        return ConceptMatch(None, 0.0, 0, DiscardReason.NO_MATCH, ())

    def compatible(concept: Concept) -> bool:
        return unit_hint is None or concept.unit == unit_hint

    # The unit hint is applied only to the strongest evidence tier. It can
    # break a tie between equally good candidates, but it can never demote
    # the best candidate in favour of a weaker one: if the best-fitting
    # concept has the wrong unit, the number is unresolved, not reassigned.
    with_phrase = [s for s in scored if s[1] is not None]
    if with_phrase:
        top_key = max(s[1] for s in with_phrase)
        top = [s for s in with_phrase if s[1] == top_key]
        weight = top_key[0]
        all_ids = tuple(sorted(s[0].id for s in top))
        ok = [s for s in top if compatible(s[0])]
        if not ok:
            return ConceptMatch(None, 0.0, 0, DiscardReason.NO_MATCH, all_ids)
        unit_helped = len(ok) < len(top)
        if len(ok) == 1:
            cue_ev = ok[0][2]
            base = weight * (0.9 + 0.1 * cue_ev)
            if unit_helped:
                return ConceptMatch(ok[0][0].id, TIER2_DISCOUNT * base, 2, None, all_ids)
            return ConceptMatch(ok[0][0].id, base, 1, None, all_ids)
        best_cue = max(s[2] for s in ok)
        winners = [s for s in ok if s[2] >= best_cue - _EPS]
        if len(winners) == 1 and best_cue > _EPS:
            conf = TIER2_DISCOUNT * weight * (0.9 + 0.1 * best_cue)
            return ConceptMatch(winners[0][0].id, conf, 2, None, all_ids)
        return ConceptMatch(None, 0.0, 0, DiscardReason.AMBIGUOUS, all_ids)

    # cue words only
    best_cue = max(s[2] for s in scored)
    top = [s for s in scored if s[2] >= best_cue - _EPS]
    all_ids = tuple(sorted(s[0].id for s in top))
    if best_cue + _EPS < CUE_ONLY_MIN_EVIDENCE:
        return ConceptMatch(None, 0.0, 0, DiscardReason.NO_MATCH, all_ids)
    ok = [s for s in top if compatible(s[0])]
    if not ok:
        return ConceptMatch(None, 0.0, 0, DiscardReason.NO_MATCH, all_ids)
    if len(ok) > 1:
        return ConceptMatch(None, 0.0, 0, DiscardReason.AMBIGUOUS, all_ids)
    conf = CUE_ONLY_SCALE * best_cue
    if len(ok) < len(top):
        conf *= TIER2_DISCOUNT
    if conf + _EPS < MIN_ACCEPT_CONFIDENCE:
        return ConceptMatch(None, 0.0, 0, DiscardReason.NO_MATCH, all_ids)
    return ConceptMatch(ok[0][0].id, conf, 2 if len(ok) < len(top) else 1, None, all_ids)


def match_phrase(phrase: str, registry: ConceptRegistry, unit_hint: Optional[str] = None) -> ConceptMatch:
    """Resolve a bare phrase (no number) to a concept, e.g. to resolve a
    goal such as "take home pay". The whole phrase is treated as leading
    context. Unresolved phrases return ``concept_id=None``; nothing is guessed."""
    return _score_context(_words([t.lower() for t in _TOKEN_RE.findall(phrase)]), (), registry, unit_hint)


# --------------------------------------------------------------------------
# public entry point
# --------------------------------------------------------------------------

def extract_facts(
    text: str,
    registry: ConceptRegistry,
    time: Union[date, datetime],
    source: str = "user_query",
) -> LResult:
    """Run L over ``text``: GIVEN facts for numbers that resolve to a
    concept in ``registry``, and a report of every number that did not.

    ``time`` is the date the stated figures apply to (a plain date or an
    aware datetime, as for ``Fact``); it is required, never defaulted to
    "now".
    """
    if not isinstance(text, str):
        raise TypeError("text must be a string")
    if isinstance(time, datetime):
        if time.tzinfo is None or time.tzinfo.utcoffset(time) is None:
            raise FactValidationError("time must be a plain date or a timezone-aware datetime")
    elif not isinstance(time, date):
        raise FactValidationError("time is required: a plain date or a timezone-aware datetime")

    resolved: List[Tuple[_Number, ConceptMatch]] = []
    discarded: List[DiscardedNumber] = []

    for num in _find_numbers(text):
        m = _score_context(num.leading, num.trailing, registry, num.unit_hint)
        if m.concept_id is None:
            detail = {
                DiscardReason.NO_MATCH: "no concept matches the words around this number"
                                        + (f" with unit {num.unit_hint!r}" if num.unit_hint else ""),
                DiscardReason.AMBIGUOUS: "several concepts fit equally well; not guessing",
            }[m.reason]
            discarded.append(DiscardedNumber(num.raw, num.value, num.start, num.end, m.reason, m.candidates, detail))
        else:
            resolved.append((num, m))

    # One value per concept: repeats are de-duplicated, contradictions dropped.
    by_concept: Dict[str, List[Tuple[_Number, ConceptMatch]]] = {}
    for num, m in resolved:
        by_concept.setdefault(m.concept_id, []).append((num, m))

    keep: List[Tuple[_Number, ConceptMatch]] = []
    for cid, group in by_concept.items():
        values = {n.value for n, _ in group}
        if len(values) > 1:
            for n, _ in group:
                discarded.append(DiscardedNumber(
                    n.raw, n.value, n.start, n.end, DiscardReason.CONFLICTING_VALUES, (cid,),
                    f"{len(group)} different numbers resolve to '{cid}'; cannot tell which is meant"))
            continue
        keep.append(group[0])
        for n, _ in group[1:]:
            discarded.append(DiscardedNumber(n.raw, n.value, n.start, n.end, DiscardReason.DUPLICATE, (cid,),
                                             f"repeats an earlier number for '{cid}'"))

    keep.sort(key=lambda nm: nm[0].start)
    facts = tuple(
        Fact(
            value=n.value,
            concept=m.concept_id,
            time=time,
            source=source,
            provenance=(f"L:closed-vocabulary tier{m.tier}", f"span:{n.start}-{n.end}", f"text:{n.raw}"),
            confidence=min(1.0, max(0.0, m.confidence)),
            status=FactStatus.GIVEN,
        )
        for n, m in keep
    )
    discarded.sort(key=lambda d: (d.start, d.reason.value))
    return LResult(facts=facts, discarded=tuple(discarded))
