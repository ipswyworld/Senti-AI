"""
executive_function/goal_decomposition/ - Decomposes complex high-level goals
into a structured directed acyclic graph (DAG) of subtasks.
"""
from dataclasses import dataclass, field
from typing import List, Dict, Any


@dataclass
class SubTask:
    id: str
    description: str
    dependencies: List[str] = field(default_factory=list)
    status: str = "pending"  # "pending", "running", "completed", "failed"
    result: Any = None


class GoalDecomposer:
    """Decomposes a user query or system objective into a detailed checklist of tasks."""

    def decompose(self, goal: str, context: Dict[str, Any] = None) -> List[SubTask]:
        """Decomposes the primary goal into sequential subtasks with dependency mappings."""
        # Clean query matching to generate domain-appropriate subtasks
        goal_lower = goal.lower()
        subtasks = []

        if "paye" in goal_lower or "tax" in goal_lower:
            subtasks = [
                SubTask("fetch_income_details", "Extract income, relief, and deduction parameters from query"),
                SubTask("verify_tax_tables", "Check active KRA tax tables and brackets", ["fetch_income_details"]),
                SubTask("calculate_gross_tax", "Apply rates to calculate gross tax liability", ["verify_tax_tables"]),
                SubTask("apply_reliefs", "Apply personal and insurance reliefs", ["calculate_gross_tax"]),
                SubTask("calculate_net_tax", "Produce final PAYE net liability figures", ["apply_reliefs"]),
                SubTask("format_output", "Format tax calculation with audit trail", ["calculate_net_tax"])
            ]
        elif "budget" in goal_lower:
            subtasks = [
                SubTask("extract_income_expenses", "Extract total income and discrete expense items"),
                SubTask("validate_totals", "Validate arithmetic consistency of expenses vs income", ["extract_income_expenses"]),
                SubTask("calculate_surplus", "Calculate net surplus or deficit", ["validate_totals"]),
                SubTask("generate_recommendations", "Formulate savings recommendations and alert thresholds", ["calculate_surplus"])
            ]
        else:
            # General logical decomposition
            subtasks = [
                SubTask("analyze_query", "Analyze intent and retrieve relevant contextual facts"),
                SubTask("execute_search", "Search database or tools for factual evidence", ["analyze_query"]),
                SubTask("synthesize_findings", "Synthesize findings into draft answer", ["execute_search"]),
                SubTask("validate_facts", "Check numbers and logical consistency of draft", ["synthesize_findings"]),
                SubTask("produce_final_response", "Compile final verified response", ["validate_facts"])
            ]

        return subtasks
