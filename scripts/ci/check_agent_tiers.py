#!/usr/bin/env python3
"""Every agent definition must declare a recognised `tier_required` (agent fleet audit W21).

agents/registry/src/permissions.rs::caller_may_invoke FAILS CLOSED: an unrecognised or missing tier
denies every customer. That is the right default for security, but it means a typo in one TOML
("Internal", "biz", a missing line) silently disables that agent for all customers. This check turns
that silent outage into a CI failure.

Also prints how many of the agents each caller tier can reach. That table mirrors the Rust rule
(hierarchy: personal < business < institutional; staff reaches all; internal is staff-only) purely for
reporting; the Rust function remains the source of truth and has its own truth-table tests.

Usage: python scripts/ci/check_agent_tiers.py    (exit 1 on any problem)
"""
import sys
import tomllib
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
KNOWN = ("personal", "business", "institutional", "internal")
CUSTOMER_ORDER = ("personal", "business", "institutional")


def main() -> int:
    problems = []
    tiers = {}
    for path in sorted((ROOT / "agents").rglob("*.toml")):
        try:
            data = tomllib.loads(path.read_text(encoding="utf-8"))
        except Exception as exc:                         # a broken TOML would also fail to load at runtime
            problems.append(f"{path.relative_to(ROOT).as_posix()}: unreadable TOML ({exc})")
            continue
        if "key" not in data or "permissions" not in data:
            continue                                      # not an agent definition
        tier = data["permissions"].get("tier_required")
        rel = path.relative_to(ROOT).as_posix()
        if tier is None:
            problems.append(f"{rel}: agent '{data['key']}' has no tier_required (denied to every customer)")
        elif tier not in KNOWN:
            problems.append(f"{rel}: agent '{data['key']}' has unrecognised tier_required {tier!r} (expected one of {', '.join(KNOWN)})")
        else:
            tiers[data["key"]] = tier

    counts = Counter(tiers.values())
    for tier in KNOWN:
        if counts[tier] == 0:
            problems.append(f"no agent declares tier_required = {tier!r}; the fleet data looks wrong")

    if problems:
        print("Agent tier check FAILED:")
        for p in problems:
            print("  " + p)
        return 1

    print(f"Agent tier check passed: {len(tiers)} agents, all with a recognised tier_required.")
    print("  declared:  " + ", ".join(f"{t}={counts[t]}" for t in KNOWN))
    for caller in CUSTOMER_ORDER:
        reach = sum(1 for t in tiers.values() if t in CUSTOMER_ORDER and CUSTOMER_ORDER.index(t) <= CUSTOMER_ORDER.index(caller))
        print(f"  a {caller:13} caller can reach {reach} agents")
    print(f"  a {'staff':13} caller can reach {len(tiers)} agents")
    return 0


if __name__ == "__main__":
    sys.exit(main())
