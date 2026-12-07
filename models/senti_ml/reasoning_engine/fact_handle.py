"""
FHP E1 + E5: fact handles and their validity binding.

A tool that computes a fact returns a FactHandle instead of a raw number. The language model only ever sees
:meth:`FactHandle.model_view`: an id it can cite as ``<f1>``, a type, a label, the rule it was computed under and
whether it is mandatory. The value is not in that view, so the model cannot copy, round or mistype it; the
deterministic renderer (fhp_render.py) puts the value in afterwards.

Every handle is bound to the rule version that produced it (``rule`` = "<rule family>@<version>", with that
version's ``valid_from`` / ``valid_to`` and ``jurisdiction``). :func:`check_validity` compares that binding with
the question's date and jurisdiction before anything is rendered:

  * the handle's version covers the date and jurisdiction            -> None (fine)
  * another version of that jurisdiction is in force on that date    -> Refused(STALE_RULE)
  * no version of that jurisdiction covers that date                 -> Refused(NO_RULE)
  * the question is about a different jurisdiction                   -> Refused(OUT_OF_SCOPE)

Rule versions come from the shared statutory rule files (models/senti_ml/tools/formulas/rule_versions.py, the same
files the Rust fee engine compiles in).
"""
from __future__ import annotations

import math
import re
from dataclasses import dataclass, field
from datetime import date
from numbers import Real
from typing import Any, Dict, Optional, Tuple

from ..tools.formulas.rule_versions import NoRuleError, rule_versions, select_pack

from .result import RefusalCode, Refused

_TYPE = re.compile(r"^(Money\([A-Z]{3}\)|Percent|Count|Rate)$")
_ID = re.compile(r"^f[0-9]+$")


@dataclass(frozen=True)
class FactHandle:
    id: str                    # "f1": what the model writes as <f1>
    type: str                  # "Money(KES)", "Percent", "Count" or "Rate"
    label: str                 # "PAYE"
    rule: str                  # "PAYE@KE-2024-12-27": rule family @ rule version
    jurisdiction: str          # "kenya"
    valid_from: date
    valid_to: Optional[date]   # inclusive; None = still in force
    formula_id: str            # "ke_tax_kra.paye_kenya_2024"
    mandatory: bool = True     # the answer is not complete without it
    value: float = field(default=0.0, repr=False)   # internal: never in model_view()
    # Figures in the rule version that were not checked against the statute (the pack's `unverified` list), carried
    # into the replay record so answers that relied on one can be counted.
    unverified: Tuple[str, ...] = ()

    def __post_init__(self) -> None:
        if not _ID.match(self.id or ""):
            raise ValueError(f"handle id must look like f1, got {self.id!r}")
        if not _TYPE.match(self.type or ""):
            raise ValueError(f"handle type must be Money(XXX), Percent, Count or Rate, got {self.type!r}")
        if "@" not in self.rule:
            raise ValueError(f"rule must be '<family>@<version>', got {self.rule!r}")
        v = self.value
        if isinstance(v, bool) or not isinstance(v, Real) or not math.isfinite(float(v)):
            raise ValueError("handle value must be a finite number")
        object.__setattr__(self, "value", float(v))
        object.__setattr__(self, "jurisdiction", self.jurisdiction.strip().lower())
        if self.valid_to is not None and self.valid_to < self.valid_from:
            raise ValueError("valid_to is before valid_from")
        object.__setattr__(self, "unverified", tuple(self.unverified))

    @property
    def rule_version(self) -> str:
        return self.rule.split("@", 1)[1]

    @property
    def currency(self) -> Optional[str]:
        return self.type[6:9] if self.type.startswith("Money(") else None

    def model_view(self) -> Dict[str, Any]:
        """What the language model is shown. Deliberately has no value."""
        return {"id": self.id, "type": self.type, "label": self.label, "rule": self.rule, "mandatory": self.mandatory}

    def record(self) -> Dict[str, Any]:
        """Everything, value included, for the replay log (never sent to the model)."""
        return {"id": self.id, "type": self.type, "label": self.label, "rule": self.rule,
                "rule_version": self.rule_version, "jurisdiction": self.jurisdiction, "valid_from": self.valid_from.isoformat(),
                "valid_to": self.valid_to.isoformat() if self.valid_to else None,
                "formula_id": self.formula_id, "mandatory": self.mandatory, "value": self.value,
                "unverified": list(self.unverified)}

    @classmethod
    def from_record(cls, r: Dict[str, Any]) -> "FactHandle":
        return cls(id=r["id"], type=r["type"], label=r["label"], rule=r["rule"], jurisdiction=r["jurisdiction"],
                   valid_from=date.fromisoformat(r["valid_from"]),
                   valid_to=date.fromisoformat(r["valid_to"]) if r["valid_to"] else None,
                   formula_id=r["formula_id"], mandatory=r["mandatory"], value=r["value"],
                   unverified=tuple(r.get("unverified", ())))


def handle_from_rule_version(hid: str, label: str, value: float, *, family: str, version: str, jurisdiction: str,
                             formula_id: str, type: str = "Money(KES)", mandatory: bool = True) -> FactHandle:
    """Build a handle bound to a rule version, taking its validity dates from the shared rule files."""
    for pack in _versions(jurisdiction):
        if pack["version"] == version:
            return FactHandle(id=hid, type=type, label=label, rule=f"{family}@{version}", jurisdiction=jurisdiction,
                              valid_from=pack["_valid_from"], valid_to=pack["_valid_to"], formula_id=formula_id,
                              mandatory=mandatory, value=value, unverified=tuple(pack.get("unverified", ())))
    raise ValueError(f"no {jurisdiction} rule version {version!r}")


def handle_from_result(hid: str, label: str, result: Dict[str, Any], key: str, *, family: str, formula_id: str,
                       jurisdiction: str = "kenya", type: str = "Money(KES)", mandatory: bool = True) -> FactHandle:
    """A handle for one value of a formula result that carries ``rule_version`` (every ke_tax_kra function does)."""
    if "rule_version" not in result:
        raise ValueError(f"{formula_id} result has no rule_version; it cannot be bound to a rule")
    return handle_from_rule_version(hid, label, result[key], family=family, version=result["rule_version"],
                                    jurisdiction=jurisdiction, formula_id=formula_id, type=type, mandatory=mandatory)


def _versions(jurisdiction: str):
    return rule_versions(jurisdiction)


def binding_matches_rules(handle: FactHandle) -> bool:
    """True when the handle's rule version still exists in the rule files with the same validity window (a replay
    can then re-run select_pack and get the same version)."""
    for pack in _versions(handle.jurisdiction):
        if pack["version"] == handle.rule_version:
            return pack["_valid_from"] == handle.valid_from and pack["_valid_to"] == handle.valid_to
    return False


def check_validity(handle: FactHandle, question_date: date, jurisdiction: str) -> Optional[Refused]:
    """E5: None when the handle's rule version is the one in force for the question; otherwise the refusal."""
    j = jurisdiction.strip().lower()
    if j != handle.jurisdiction:
        return Refused(f"{handle.label} was computed under {handle.jurisdiction} rules; the question is about {j}.",
                       RefusalCode.OUT_OF_SCOPE, (handle.id, handle.rule, j))
    in_window = handle.valid_from <= question_date and (handle.valid_to is None or question_date <= handle.valid_to)
    if in_window:
        return None
    try:
        current = select_pack(j, question_date)["version"]
    except NoRuleError as e:
        return Refused(f"No {j} rules are held for {question_date.isoformat()}, so {handle.label} cannot be given.",
                       RefusalCode.NO_RULE, (handle.id, handle.rule, str(e)))
    return Refused(f"{handle.label} was computed under {handle.rule_version}, but {current} is in force on "
                   f"{question_date.isoformat()}.", RefusalCode.STALE_RULE, (handle.id, handle.rule, current))
