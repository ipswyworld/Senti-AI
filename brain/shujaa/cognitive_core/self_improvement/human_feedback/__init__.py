"""
self_improvement/human_feedback/ - Collects and aggregates human-in-the-loop corrections.
"""
from typing import Dict, Any, List


class FeedbackLoopManager:
    """Stores user evaluation ratings and corrections to tune prompt parameters."""

    def __init__(self):
        self.feedback_records: List[Dict[str, Any]] = []

    def record_feedback(self, query: str, response: str, score: int, correction: str = ""):
        """Saves a feedback record (score 1-5, and correction text)."""
        self.feedback_records.append({
            "query": query,
            "response": response,
            "rating": score,
            "correction": correction
        })

    def get_average_rating(self) -> float:
        """Calculates average rating across all human feedback records."""
        if not self.feedback_records:
            return 5.0
        return sum(r["rating"] for r in self.feedback_records) / len(self.feedback_records)
