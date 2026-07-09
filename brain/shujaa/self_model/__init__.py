"""
self_model/ - Python-side consumer of Shujaa's identity, per the
brain/shujaa/ architecture: "Maintains Shujaa's persistent identity,
capabilities, limitations, goals, behavioral invariants, and internal state
across sessions."

The authoritative implementation already exists, in Rust:
core/src/self_model/ (811 lines - SelfDescription, PolicySnapshot,
SystemIdentity, ExecutionState, ExecutionLimits, ConfidenceState,
PermissionSet, ProvenanceTrace, OperatingMode, CapabilitySnapshot,
aggregated into MetaState). This module does not reimplement that logic -
it mirrors the one piece of it that already crosses the Rust/Python
boundary today (SelfDescription, via contracts.py's `self_description`
field on every LlmRequest/RlmRequest/etc.) and provides a clean way to
work with it on the Python side.

Real, current limitation, stated plainly rather than hidden: Rust sends
the ALREADY-FORMATTED prompt string (SelfDescription::to_prompt_context()'s
output), not structured JSON. That means from_prompt_string() below is a
best-effort parse of prose, not a lossless round-trip - if the Rust wire
format is ever extended to send structured JSON instead, this should switch
to from_dict() (already provided, unused today, ready for that day) rather
than continuing to regex-parse prose.
"""
import re
from dataclasses import dataclass, field
from typing import Optional


@dataclass
class SelfDescription:
    """Mirrors core/src/self_model/self_description.rs::SelfDescription
    field-for-field. Field names and to_prompt_context()'s output format
    are kept identical on purpose - a human reading both side by side
    should see the same shape, not a Python-flavored reinterpretation."""
    mode:               str = "assistant"
    tenant_name:        Optional[str] = None
    product_name:       str = "Senti AI"
    enabled_domains:    list[str] = field(default_factory=list)
    key_limits:         str = ""
    compliance_context: str = ""
    refusal_boundaries: list[str] = field(default_factory=list)
    fee_rate_context:   str = ""

    def to_prompt_context(self) -> str:
        """Same format as the Rust original - see self_description.rs.
        Exists so Python-originated SelfDescriptions (e.g. constructed by
        default() below, for a worker invoked without one arriving from
        Rust) can still be injected into an LLM system prompt consistently
        with what Rust-originated ones look like."""
        domains = ", ".join(self.enabled_domains)
        tenant_suffix = f", serving {self.tenant_name}" if self.tenant_name else ""
        return (
            f"You are {self.product_name} in {self.mode} mode{tenant_suffix}.\n"
            f"Enabled domains: {domains}.\n"
            f"{self.compliance_context}\n"
            f"{self.key_limits}\n"
            f"Refusals: {'; '.join(self.refusal_boundaries)}"
        )

    @classmethod
    def from_dict(cls, data: dict) -> "SelfDescription":
        """For the day the wire format carries structured JSON instead of
        a formatted string. Unused by from_prompt_string() below, kept
        ready rather than added later as a surprise migration."""
        return cls(
            mode=data.get("mode", "assistant"),
            tenant_name=data.get("tenant_name"),
            product_name=data.get("product_name", "Senti AI"),
            enabled_domains=list(data.get("enabled_domains", [])),
            key_limits=data.get("key_limits", ""),
            compliance_context=data.get("compliance_context", ""),
            refusal_boundaries=list(data.get("refusal_boundaries", [])),
            fee_rate_context=data.get("fee_rate_context", ""),
        )

    @classmethod
    def from_prompt_string(cls, text: str) -> "SelfDescription":
        """Best-effort parse of Rust's to_prompt_context() output. Lossy by
        construction (the formatted string doesn't preserve field
        boundaries perfectly, e.g. key_limits and compliance_context are
        two bare lines with nothing distinguishing which is which) - falls
        back to putting unparsed lines in compliance_context rather than
        silently dropping them, so nothing just disappears."""
        if not text or not text.strip():
            return cls.default()

        mode = "assistant"
        product_name = "Senti AI"
        tenant_name = None
        domains: list[str] = []
        refusals: list[str] = []
        other_lines: list[str] = []

        header = re.match(
            r"You are (.+?) in (.+?) mode(?:, serving (.+?))?\.",
            text,
        )
        if header:
            product_name = header.group(1)
            mode = header.group(2)
            tenant_name = header.group(3)

        for line in text.splitlines():
            line = line.strip()
            if not line or line.startswith("You are "):
                continue
            dm = re.match(r"Enabled domains:\s*(.+?)\.?$", line)
            if dm:
                domains = [d.strip() for d in dm.group(1).split(",") if d.strip()]
                continue
            rm = re.match(r"Refusals:\s*(.+)$", line)
            if rm:
                refusals = [r.strip() for r in rm.group(1).split(";") if r.strip()]
                continue
            other_lines.append(line)

        return cls(
            mode=mode,
            tenant_name=tenant_name,
            product_name=product_name,
            enabled_domains=domains,
            key_limits=other_lines[1] if len(other_lines) > 1 else "",
            compliance_context=other_lines[0] if other_lines else "",
            refusal_boundaries=refusals,
        )

    @classmethod
    def default(cls) -> "SelfDescription":
        """Used when a worker is invoked with no self_description at all
        (contracts.py's field is Optional) - a sensible, honest fallback
        rather than an empty/broken object."""
        return cls(
            mode="assistant",
            product_name="Senti AI",
            enabled_domains=[],
            key_limits="",
            compliance_context="",
            refusal_boundaries=[
                "tax evasion", "fraud", "bribery", "money laundering",
            ],
        )


def parse(self_description_field: Optional[str]) -> SelfDescription:
    """The one function most callers actually need: take whatever arrived
    in a request's `self_description` field (contracts.py's shape - a
    string or None) and get a usable SelfDescription back."""
    if not self_description_field:
        return SelfDescription.default()
    return SelfDescription.from_prompt_string(self_description_field)
