# intelligence/domain_intelligence/optimization/knowledge_base.py
# Superpacks — optimization domain, backing the Decision Engine and
# analytics.scenario_planner's underlying methodology.

KNOWLEDGE_BASE = {
    "multi_criteria_decision_making": {
        "name": "Multi-Criteria Decision-Making Fundamentals",
        "regulatory_basis": "General operations research practice, not statute",
        "authority": "General practice",
        "description": (
            "Weighted-sum scoring (what the Decision Engine, core/src/decision_engine, "
            "actually implements) is the simplest multi-criteria method — it requires "
            "criteria to be normalized onto a common scale first and assumes criteria "
            "trade-offs are linear, which is a real simplifying assumption more sophisticated "
            "methods (e.g. AHP, outranking methods) relax at the cost of added complexity."
        ),
        "common_edge_cases": [
            "Weighted-sum scoring can produce a 'compensatory' result where a candidate's severe weakness on one critical criterion is masked by strength on others — for decisions with a genuine hard constraint (e.g. regulatory minimum), a threshold filter should run before weighted scoring, not be folded into the weights.",
        ],
    },
    "optimization_under_constraints": {
        "name": "Optimization Under Constraints",
        "regulatory_basis": "General operations research practice",
        "authority": "General practice",
        "description": (
            "Real business optimization problems (e.g. inventory allocation, staff "
            "scheduling) almost always have hard constraints (budget ceiling, minimum staffing "
            "level, regulatory capital minimum) alongside the objective being optimized — "
            "an 'optimal' solution that violates a hard constraint isn't actually feasible, "
            "regardless of how good its objective-function score looks."
        ),
        "common_edge_cases": [
            "A model that only ranks options by objective score without explicitly checking hard constraints can surface an infeasible 'best' option — constraint satisfaction should gate candidates before ranking, not be treated as just another weighted criterion.",
        ],
    },
    "sensitivity_analysis": {
        "name": "Sensitivity Analysis in Decision Models",
        "regulatory_basis": "General decision-analysis practice",
        "authority": "General practice",
        "description": (
            "Testing how much a decision's recommended outcome changes as input assumptions "
            "(criterion weights, uncertain data points) vary within a plausible range reveals "
            "whether a recommendation is robust or fragile — a decision that flips easily under "
            "small, plausible input changes deserves much less confidence than one that's "
            "stable across a wide range of reasonable assumptions."
        ),
        "common_edge_cases": [
            "A recommendation presented without any sensitivity context can look more certain than it actually is — pairing a Decision Engine ranking with 'how much would the weights need to change to flip this result' is a meaningfully more honest presentation than the ranking alone.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
