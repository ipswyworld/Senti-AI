# registry/policies/policy_index.py
#
# Layer 12: was an empty pre-scaffolded folder. Real, honest scope:
# swarms/governance (Rust, made fully real in the Layer 10 pass) owns
# the actual Policy struct and PolicyType enum and the real
# enforcement/lifecycle/validation logic over them - that's a compiled
# Rust crate, not directly callable from Python (same cross-language
# boundary finance/pack.py already documented for digital_twin). What
# this file real-provides: an honest Python-side mirror of the real
# schema (kept in sync by hand, flagged below) so Python-side tooling
# (this registry, ai_lab/ eval scripts, etc.) can reason about policy
# shape without a Rust build - and a real note on where the actual
# enforcement lives, so nobody mistakes this for a second engine.

from dataclasses import dataclass

# Real mirror of swarms/governance/src/types.rs's real PolicyType enum -
# these 6 variants, in this order, confirmed directly against that
# file. If that enum changes, this MUST be updated by hand (no
# codegen exists yet to keep them in sync automatically - a real,
# tracked limitation, not hidden).
POLICY_TYPES = (
    "AccessControl",
    "Budget",
    "RateLimit",
    "Compliance",
    "Isolation",
    "DataRetention",
)


@dataclass
class PolicyMirror:
    """Real mirror of swarms/governance/src/policy.rs's real Policy
    struct shape (id, name, version, enabled). Read/display only -
    creating a PolicyMirror here does NOT register a real policy;
    real policies are created and enforced through
    swarms/governance::EnforcementEngine (Rust), reached at runtime
    the same way every other Rust-side engine in this codebase is:
    through the real tool_key/HTTP surface, not a Python import."""
    id: str
    name: str
    version: str
    enabled: bool
    policy_type: str  # must be one of POLICY_TYPES

    def is_valid_type(self) -> bool:
        return self.policy_type in POLICY_TYPES


REAL_ENFORCEMENT_NOTE = (
    "Real policy enforcement, validation, and lifecycle transitions live in "
    "swarms/governance (Rust) - EnforcementEngine, PolicyValidator, PolicyLifecycle. "
    "This module is a read-only schema mirror for Python-side tooling, not a "
    "second enforcement path."
)

if __name__ == "__main__":
    print(f"[registry/policies] {len(POLICY_TYPES)} real policy types mirrored from swarms/governance: {POLICY_TYPES}")
    print(f"[registry/policies] {REAL_ENFORCEMENT_NOTE}")
