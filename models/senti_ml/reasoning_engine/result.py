"""
R-8: the result type of the decision layer D.

    R = Answer(value, confidence) | Refused(reason, code) | Clarify(question, options)

Per SENTI_REASONING_ENGINE.md, an answer's confidence (how likely the VALUE is
correct) and a refusal are different kinds of claim, so they are different
types rather than one record with an optional field. A caller must branch on
the type; there is no way to read a "value" off a refusal by accident.

``Refused.code`` is machine-readable (:class:`RefusalCode`); ``reason`` is the
human-readable sentence. Optional ``details`` carries structured specifics
(e.g. the concepts that are missing) so a caller can ask a follow-up question
without parsing prose.

FHP (Fact-Handle Protocol, E4): STALE_RULE, NO_RULE and OUT_OF_SCOPE are rule-level refusals raised when a fact's
rule version does not cover the question's date or jurisdiction; :class:`Clarify` is not a refusal but a request
for one missing choice, with the options to offer. The original five codes are unchanged.

Note: the design doc's ``Refused(reason, rho)`` also mentions a certainty rho
that refusing is correct. That is not modelled here; the requested contract is
``Refused(reason, code)``. It can be added as a defaulted field later without
breaking callers.
"""

from __future__ import annotations

import math
from dataclasses import dataclass
from enum import Enum
from numbers import Real
from typing import Any, Dict, Tuple, Union


class RefusalCode(str, Enum):
    NO_PLAN = "no_plan"                    # no formula chain reaches the goal
    HARD_GATED = "hard_gated"              # the only route is a confirmed fake/buggy formula
    MISSING_INPUTS = "missing_inputs"      # a route exists but required facts are absent
    LOW_CONFIDENCE = "low_confidence"      # a value exists but confidence is below the floor
    EXECUTION_ERROR = "execution_error"    # a planned formula failed or returned a non-number
    # FHP (E4): rule validity
    STALE_RULE = "stale_rule"              # the fact was computed under a rule version not in force on the question's date
    NO_RULE = "no_rule"                    # no rule version covers the question's date or jurisdiction at all
    OUT_OF_SCOPE = "out_of_scope"          # the question is outside what the fact (or the system) covers, e.g. another jurisdiction
    # R-5: the Agent Challenge Loop (A)
    CHALLENGED = "challenged"              # a specialist agent disputed the computed value with high confidence


@dataclass(frozen=True)
class Answer:
    value: float
    confidence: float
    # Explanation metadata, not part of the R-8 contract: which goal concept
    # this answers and which formulas (in execution order) produced it.
    goal: str = ""
    formulas: Tuple[str, ...] = ()

    def __post_init__(self) -> None:
        v = self.value
        if isinstance(v, bool) or not isinstance(v, Real) or not math.isfinite(float(v)):
            raise ValueError(f"Answer.value must be a finite number, got {v!r}")
        object.__setattr__(self, "value", float(v))
        c = self.confidence
        if isinstance(c, bool) or not isinstance(c, Real) or not 0.0 <= float(c) <= 1.0:
            raise ValueError(f"Answer.confidence must be in [0, 1], got {c!r}")
        object.__setattr__(self, "confidence", float(c))
        object.__setattr__(self, "formulas", tuple(self.formulas))

    def to_dict(self) -> Dict[str, Any]:
        return {"type": "answer", "value": self.value, "confidence": self.confidence,
                "goal": self.goal, "formulas": list(self.formulas)}


@dataclass(frozen=True)
class Refused:
    reason: str
    code: RefusalCode
    details: Tuple[str, ...] = ()

    def __post_init__(self) -> None:
        if not isinstance(self.reason, str) or not self.reason.strip():
            raise ValueError("Refused.reason must be non-empty text")
        if not isinstance(self.code, RefusalCode):
            try:
                object.__setattr__(self, "code", RefusalCode(self.code))
            except ValueError:
                raise ValueError(f"Refused.code must be a RefusalCode, got {self.code!r}") from None
        object.__setattr__(self, "details", tuple(self.details))

    def to_dict(self) -> Dict[str, Any]:
        return {"type": "refused", "reason": self.reason, "code": self.code.value,
                "details": list(self.details)}


@dataclass(frozen=True)
class Clarify:
    """Ask the user one question before answering: `ask_user` is the prompt, `options` the choices to offer
    (at least two), `about` the slot being clarified (e.g. "rent_type"). Not a refusal: answering it resumes."""
    ask_user: str
    options: Tuple[str, ...]
    about: str = ""

    def __post_init__(self) -> None:
        if not isinstance(self.ask_user, str) or not self.ask_user.strip():
            raise ValueError("Clarify.ask_user must be non-empty text")
        opts = tuple(self.options)
        if len(opts) < 2 or any(not isinstance(o, str) or not o.strip() for o in opts) or len(set(opts)) != len(opts):
            raise ValueError("Clarify.options must be at least two distinct non-empty strings")
        object.__setattr__(self, "options", opts)

    def to_dict(self) -> Dict[str, Any]:
        return {"type": "clarify", "ask_user": self.ask_user, "options": list(self.options), "about": self.about}


Result = Union[Answer, Refused, Clarify]


def is_answer(result: Result) -> bool:
    return isinstance(result, Answer)
