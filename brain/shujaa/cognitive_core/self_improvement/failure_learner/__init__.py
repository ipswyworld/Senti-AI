"""
self_improvement/failure_learner/ - Evaluates failures and records remediation rules.
"""
from typing import Dict, Any, List


class FailureLearner:
    """Analyzes task and reasoning failures to generate systemic correction policies."""

    def __init__(self):
        # List of observed failure records
        self.failure_log: List[Dict[str, Any]] = []
        # General learned rules mapping error patterns to corrections
        self.learned_rules: Dict[str, str] = {
            "rate_limit": "Switch to fallback model backend and increase retry backoff.",
            "unverified_figures": "Force fee_engine recalculation instead of model estimating numbers.",
            "invalid_intent": "Apply perception query normalization before routing to intent_worker."
        }

    def learn_from_failure(self, task_id: str, error_msg: str, context: Dict[str, Any]) -> Dict[str, Any]:
        """Examines a failure event and returns/records a correction rule."""
        self.failure_log.append({
            "task_id": task_id,
            "error": error_msg,
            "context": context
        })

        # Match error message to rules
        matching_remedy = "Escalate to developer/operator logs."
        for pattern, correction in self.learned_rules.items():
            if pattern in error_msg.lower():
                matching_remedy = correction
                break

        return {
            "task_id": task_id,
            "remediation_rule": matching_remedy,
            "logged": True
        }
