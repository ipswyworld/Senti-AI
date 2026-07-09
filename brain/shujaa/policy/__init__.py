"""
policy/ - per the brain/shujaa/ architecture: "Central runtime policy engine
governing AI behavior, permissions, operational rules, governance decisions,
and execution constraints. Tenant-specific policies become inputs to this
engine rather than replacing it."

The authoritative source is core/src/self_model/policy_snapshot.rs's
PolicySnapshot, wired into a real core::policies::evaluate Policy Engine in
Rust. This module mirrors that struct's exact shape and methods in Python.

Stated plainly, not hidden: as of this module's creation, NOTHING sends
PolicySnapshot data across the Rust/Python boundary. contracts.py's request
shapes (LlmRequest, RlmRequest, IntentRequest, SummaryRequest) carry
self_description but no policy field - policy enforcement today happens
entirely on the Rust side, before and after Python workers are called, not
inside them. This class exists so that the moment a policy snapshot DOES
get threaded through (e.g. a new `policy_snapshot: Optional[dict]` field
added to contracts.py's requests), there's already a correct, tested Python
representation ready to receive it via from_dict() - not a scramble to
design one at that point. permissive_default() is explicit about being a
placeholder, not a real security boundary, so nothing downstream mistakes
"nothing wired up yet" for "policy says this is fine."
"""
from dataclasses import dataclass, field
from typing import Optional


@dataclass
class PolicySnapshot:
    """Mirrors core/src/self_model/policy_snapshot.rs::PolicySnapshot
    field-for-field, including the three check methods, so a reader
    familiar with the Rust struct recognizes this immediately."""
    version:              int = 1
    max_amount_kes:        Optional[float] = None
    requires_approval:     list[str] = field(default_factory=list)
    blocked_capabilities:  list[str] = field(default_factory=list)
    kill_switches:         list[str] = field(default_factory=list)
    jurisdiction:          list[str] = field(default_factory=list)
    compliance_labels:     list[str] = field(default_factory=list)
    audit_level:           str = "basic"
    allowed_capabilities:  list[str] = field(default_factory=list)
    step_up_threshold_kes: Optional[float] = None
    required_auth_level:   str = "basic"

    def is_killed(self, item: str) -> bool:
        return item in self.kill_switches

    def needs_approval(self, cap_id: str) -> bool:
        return cap_id in self.requires_approval

    def is_blocked(self, cap_id: str) -> bool:
        return cap_id in self.blocked_capabilities

    def is_allowed(self, cap_id: str) -> bool:
        """Not in the Rust original (which only ever checked blocked_
        capabilities against a list per its own Wave 1.10 comment) - added
        here because allowed_capabilities is part of the struct but the
        Rust methods never actually check it as an allow-list. Matches
        Rust's own documented fix (Wave 1.10: "the tenant's
        allowed_capabilities allow-list itself was loaded... but never
        actually enforced anywhere downstream") - enforcing it here rather
        than reproducing the same gap on the Python side."""
        if self.allowed_capabilities and cap_id not in self.allowed_capabilities:
            return False
        return not self.is_blocked(cap_id)

    def compliance_summary(self) -> str:
        if not self.compliance_labels:
            return ""
        return f"{', '.join(self.compliance_labels)} compliance active"

    @classmethod
    def from_dict(cls, data: dict) -> "PolicySnapshot":
        return cls(
            version=data.get("version", 1),
            max_amount_kes=data.get("max_amount_kes"),
            requires_approval=list(data.get("requires_approval", [])),
            blocked_capabilities=list(data.get("blocked_capabilities", [])),
            kill_switches=list(data.get("kill_switches", [])),
            jurisdiction=list(data.get("jurisdiction", [])),
            compliance_labels=list(data.get("compliance_labels", [])),
            audit_level=data.get("audit_level", "basic"),
            allowed_capabilities=list(data.get("allowed_capabilities", [])),
            step_up_threshold_kes=data.get("step_up_threshold_kes"),
            required_auth_level=data.get("required_auth_level", "basic"),
        )

    @classmethod
    def permissive_default(cls) -> "PolicySnapshot":
        """NOT a real policy - a placeholder for contexts where nothing
        wired a real snapshot in yet. Named permissive_default (not
        just default) deliberately, so a caller reading `policy =
        PolicySnapshot.permissive_default()` in a diff or a log sees
        immediately that no real enforcement is happening, rather than
        assuming a name like `default()` means "the normal safe policy"."""
        return cls()


def parse(policy_field: Optional[dict]) -> PolicySnapshot:
    """Mirrors self_model.parse()'s shape for consistency. Today
    policy_field will always be None (see module docstring) - this exists
    so callers can write `policy = policy.parse(req.policy_snapshot)`
    today and have it start working the moment that field is real,
    without a second code change at that point."""
    if not policy_field:
        return PolicySnapshot.permissive_default()
    return PolicySnapshot.from_dict(policy_field)
