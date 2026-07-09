"""
truth_validation/ - per the brain/shujaa/ architecture: "Verifies factual
consistency, validates calculations, cross-checks retrieved knowledge,
detects hallucinations, and determines confidence before output."

Deliberately deterministic, not another LLM call - reflection/ already
covers LLM-based self-critique (a model judging a model, one level of
indirection). This module does the one kind of hallucination check that
doesn't need a model at all: does the final answer contain a number that
doesn't appear anywhere in the source material it was supposed to be
grounded in? This directly operationalizes the rule already enforced
throughout ml_workers/ ("FEE numbers only from fee_engine, never
invented", stated in llm_worker.py's own system prompt) as an independent
check, rather than trusting the model followed its own instructions.

Heuristic, stated plainly: this will have false positives (a legitimate
"Section 4" reference, a date component, a percentage restated in a
different form) and false negatives (a wrong number that happens to also
appear elsewhere in the source, or a hallucinated claim with no numbers in
it at all - numeric consistency is not the same as factual consistency).
Same honesty standard as evaluate.py's content_overlap: useful signal,
not proof.
"""
import re
from dataclasses import dataclass, field


@dataclass
class ValidationResult:
    is_consistent:       bool
    unverified_numbers:  list[str] = field(default_factory=list)
    source_number_count: int = 0
    answer_number_count: int = 0


# Matches numbers with optional thousands separators and decimals:
# 12500, 12,500, 12500.50, 12,500.50, 16.5 - not bare single digits like
# "1" or "2" alone, since those are far more likely to be legitimate
# prose (list markers, "one of two options") than a figure worth
# checking; three-or-more-digit numbers are what actually matter for
# "did the model invent a KES amount". \d+ (not \d{1,3}) for the leading
# group specifically so plain multi-digit numbers with NO thousands
# separator (12500, not 12,500) still match - a first version of this
# regex capped the leading group at 3 digits, which silently matched
# zero digits of any comma-less number over 999.
_NUMBER_RE = re.compile(r"\b\d+(?:,\d{3})*(?:\.\d+)?\b")


def extract_numbers(text: str, min_digits: int = 3) -> set[str]:
    """Returns normalized (commas stripped) numeric strings found in text,
    filtered to those with at least min_digits significant digits before
    the decimal point - excludes small numbers (percentages under 100,
    list indices, single-digit counts) that are usually not the kind of
    figure this module is meant to catch."""
    found = set()
    for m in _NUMBER_RE.finditer(text):
        raw = m.group()
        normalized = raw.replace(",", "")
        integer_part = normalized.split(".")[0]
        if len(integer_part) >= min_digits:
            found.add(normalized)
    return found


def check_numeric_consistency(answer: str, source: str, min_digits: int = 3) -> ValidationResult:
    """source is whatever the answer was supposed to be grounded in -
    typically a fee_result JSON string, retrieved document text, or tool
    output (perception.normalize_tool_result's .text is a natural fit
    here). Any number in the answer with >= min_digits digits that
    doesn't appear anywhere in source is flagged as unverified."""
    answer_numbers = extract_numbers(answer, min_digits)
    source_numbers = extract_numbers(source, min_digits)
    unverified = sorted(answer_numbers - source_numbers)
    return ValidationResult(
        is_consistent=len(unverified) == 0,
        unverified_numbers=unverified,
        source_number_count=len(source_numbers),
        answer_number_count=len(answer_numbers),
    )
