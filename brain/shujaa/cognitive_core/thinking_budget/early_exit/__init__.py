"""
thinking_budget/early_exit/ - Decides if cognitive loops can terminate early.
"""
from typing import Dict, Any, List


class EarlyExitEvaluator:
    """Evaluates task execution states to exit cognitive runs early and save resources."""

    def should_exit_early(
        self,
        confidence: float,
        issues: List[str],
        steps_executed: int,
        min_steps: int = 2
    ) -> Dict[str, Any]:
        """Examines state metrics to determine if further execution is redundant."""
        # Safety constraint: always execute minimum steps
        if steps_executed < min_steps:
            return {"exit_early": False, "reason": "Minimum execution steps not met."}

        # Exit early if confidence is high and no validation issues are present
        if confidence >= 0.92 and len(issues) == 0:
            return {
                "exit_early": True,
                "reason": f"High confidence ({confidence}) and zero validation issues."
            }

        return {"exit_early": False, "reason": "Continued execution required."}
