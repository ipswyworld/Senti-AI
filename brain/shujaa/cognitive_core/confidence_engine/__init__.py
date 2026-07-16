"""
confidence_engine flat folder package - Computes aggregate confidence scores for answers.
"""
from typing import Dict, List, Any


class ConfidenceEngine:
    """Aggregates and scales confidence scores based on validation and model outputs."""

    def compute_aggregate_confidence(
        self,
        model_confidence: float,
        validation_errors: List[str],
        used_verified_fee: bool = False,
        domain_complexity: str = "medium"
    ) -> Dict[str, Any]:
        """Calculates final scaled confidence score and factors."""
        score = model_confidence
        factors = []

        # Adjust based on verified source usage
        if used_verified_fee:
            score = max(score, 0.95)
            factors.append("Verified figures from fee_engine utilized (+confidence).")

        # Penalize for validation errors
        if validation_errors:
            penalty = 0.15 * len(validation_errors)
            score = max(0.10, score - penalty)
            factors.append(f"Validation errors found: {validation_errors} (-confidence).")

        # Adjust for high domain complexity
        if domain_complexity == "high":
            score = max(0.10, score - 0.05)
            factors.append("High domain complexity (-confidence).")

        # Determine rating bounds
        rating = "low"
        if score >= 0.85:
            rating = "high"
        elif score >= 0.50:
            rating = "medium"

        return {
            "confidence_score": round(score, 4),
            "confidence_rating": rating,
            "contributing_factors": factors,
            "should_rethink": score < 0.40 or len(validation_errors) > 0
        }
