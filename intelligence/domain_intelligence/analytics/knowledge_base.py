# intelligence/domain_intelligence/analytics/knowledge_base.py
# Superpacks — analytics domain, backing the analytics.* tools already
# registered (breakeven, budget_variance, cashflow_forecast, cost_analysis,
# formula, kpi_calculator, profitability, revenue_breakdown, scenario_planner).

KNOWLEDGE_BASE = {
    "variance_analysis_framework": {
        "name": "Budget Variance Analysis Framework",
        "regulatory_basis": "General management accounting practice",
        "authority": "General practice",
        "description": (
            "Splitting a total variance into volume variance (did we sell/produce more or "
            "less than planned) and price/rate variance (did the unit price/cost differ from "
            "plan) gives actionable insight a single 'over/under budget' figure doesn't — "
            "analytics.budget_variance's usefulness depends on this decomposition, not just "
            "the headline number."
        ),
        "common_edge_cases": [
            "A favorable total variance can mask an unfavorable volume variance offset by a favorable price variance (or vice versa) — reporting only the net figure hides a real underlying problem.",
        ],
    },
    "kpi_selection_principles": {
        "name": "KPI Selection Principles",
        "regulatory_basis": "General management practice",
        "authority": "General practice",
        "description": (
            "A good KPI is actionable (someone can actually change it), aligned to a real "
            "business objective, and measured consistently over time — vanity metrics that "
            "look impressive but don't connect to a decision are a common failure mode in KPI "
            "dashboard design."
        ),
        "common_edge_cases": [
            "Tracking too many KPIs at once dilutes attention from the ones that actually matter — a focused set of 5-10 KPIs tied to current priorities is generally more useful than an exhaustive dashboard of 50.",
        ],
    },
    "scenario_planning_methodology": {
        "name": "Scenario Planning Methodology",
        "regulatory_basis": "General strategic planning practice",
        "authority": "General practice",
        "description": (
            "Scenario planning (analytics.scenario_planner) should model a small number of "
            "genuinely distinct, plausible futures (not just optimistic/pessimistic variants "
            "of one base case) — the value comes from stress-testing a decision against "
            "structurally different worlds, not from a sensitivity table around a single "
            "central forecast."
        ),
        "common_edge_cases": [
            "Scenarios that are all variations on 'the same story, different numbers' (e.g. all three assuming steady growth, just at different rates) don't actually test decision robustness against genuine uncertainty the way structurally different scenarios (e.g. a demand shock, a new competitor, a regulatory change) do.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
