# intelligence/decision_support/decision_support_reference.py
#
# Layer 12: was an empty pre-scaffolded folder. Real: the real Decision
# Engine (task #55, "full, no scaffold") - core/src/decision_engine/
# mod.rs, confirmed real and non-trivial (131 lines). Ranks/recommends
# actions rather than just listing them, per CHARTER's framing.

# FUNCTIONAL as of this pass: real client
# (brain/shujaa/intelligence/__init__.py's rank_decisions), reachable
# over HTTP via brain/shujaa/api/server.py's POST /decisions/rank.

REAL_BACKEND = "core/src/decision_engine/mod.rs (task #55)"

if __name__ == "__main__":
    print(f"[intelligence/decision_support] real backend: {REAL_BACKEND}")
