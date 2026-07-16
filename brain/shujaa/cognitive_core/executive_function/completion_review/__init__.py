"""
executive_function/completion_review/ - Evaluates execution results against goals.
"""
from typing import Dict, List, Any


class CompletionReviewer:
    """Evaluates final execution results against the original user goal."""

    def review_completion(self, goal: str, results: List[Dict[str, Any]]) -> Dict[str, Any]:
        """Validates outputs to check if all subtask requirements are fulfilled."""
        goal_lower = goal.lower()
        issues = []
        is_consistent = True

        # Extract values for numeric verification
        final_answer = ""
        for res in results:
            if res.get("id") in ("format_output", "produce_final_response"):
                final_answer = str(res.get("result", ""))

        if "paye" in goal_lower or "tax" in goal_lower:
            # Look for numbers in final answer
            if not final_answer or not any(char.isdigit() for char in final_answer):
                issues.append("Final answer contains no numeric calculation results.")
                is_consistent = False
            if "shujaa" in final_answer.lower() and "unverified" in final_answer.lower():
                issues.append("Answer contains warnings of unverified estimates.")
                is_consistent = False

        elif "budget" in goal_lower:
            if "surplus" not in final_answer.lower() and "deficit" not in final_answer.lower():
                issues.append("Answer lacks clear surplus or deficit statement.")
                is_consistent = False

        success = is_consistent and len(issues) == 0
        return {
            "success": success,
            "issues": issues,
            "verification_status": "passed" if success else "failed"
        }
