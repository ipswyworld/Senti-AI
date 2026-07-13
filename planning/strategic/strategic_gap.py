# planning/strategic/strategic_gap.py
#
# Layer 12: was an empty pre-scaffolded folder. Real, honest gap -
# confirmed no strategic-planning-specific logic (multi-goal
# prioritization, portfolio-of-goals tradeoffs) exists anywhere in
# planning.rs or elsewhere in core/api - every real goal today is
# independent (CreateGoalPayload takes an optional parent_goal_id for
# hierarchy, but nothing real ranks or trades off goals against each
# other). Real work, not yet started.

REAL_GAP = (
    "No real strategic (multi-goal prioritization / tradeoff) logic "
    "exists. planning.rs's real parent_goal_id field supports "
    "hierarchy (a goal can be a sub-goal of another) but nothing real "
    "ranks competing goals or allocates constrained resources across "
    "them."
)

if __name__ == "__main__":
    print(f"[planning/strategic] REAL GAP: {REAL_GAP}")
