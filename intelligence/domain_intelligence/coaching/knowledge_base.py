# intelligence/domain_intelligence/coaching/knowledge_base.py
# Superpacks — coaching domain (personal/professional financial coaching,
# backing the personal-tier finance_assistant/concierge personas' advisory tone).

KNOWLEDGE_BASE = {
    "behavioral_finance_coaching": {
        "name": "Behavioral Finance Coaching Principles",
        "regulatory_basis": "General financial coaching practice, not statute",
        "authority": "General practice",
        "description": (
            "Effective financial coaching addresses behavior (spending triggers, avoidance "
            "patterns) alongside the numbers — a technically correct budget that ignores why "
            "someone consistently overspends in a specific category rarely changes the "
            "outcome; identifying and naming the pattern is often more useful than a better "
            "spreadsheet."
        ),
        "common_edge_cases": [
            "Purely numbers-first advice ('just spend less') without acknowledging the behavioral driver behind overspending tends to fail the same way repeatedly — the advice needs to engage with the actual pattern, not just restate the arithmetic.",
        ],
    },
    "goal_setting_frameworks": {
        "name": "Financial Goal-Setting Frameworks",
        "regulatory_basis": "General coaching/practice",
        "authority": "General practice",
        "description": (
            "Specific, measurable, time-bound goals ('save KES 50,000 by December for school "
            "fees') drive follow-through far better than vague intentions ('save more money') "
            "— this connects directly to fee.budget/fee.runway's structured, numeric framing "
            "of what would otherwise be a vague intention."
        ),
        "common_edge_cases": [
            "A goal that's specific but unrealistic given actual income/expense patterns can be more discouraging than no explicit goal at all — goal-setting should be checked against fee.runway's actual cash-position reality, not set in isolation from it.",
        ],
    },
    "debt_repayment_strategy_framing": {
        "name": "Debt Repayment Strategy Framing (Avalanche vs. Snowball)",
        "regulatory_basis": "General personal finance practice",
        "authority": "General practice",
        "description": (
            "The 'avalanche' method (paying off highest-interest debt first) is mathematically "
            "optimal; the 'snowball' method (paying off smallest balance first for psychological "
            "momentum) is often more sustainable in practice — coaching should present both, "
            "since the 'wrong' one mathematically can still be the right one for a given "
            "person's actual follow-through pattern."
        ),
        "common_edge_cases": [
            "Recommending the mathematically optimal method without regard for whether the person will actually stick with it can produce a worse real-world outcome than the 'suboptimal' method they'd actually complete.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
