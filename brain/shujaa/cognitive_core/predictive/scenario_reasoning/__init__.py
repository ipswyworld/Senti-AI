"""
predictive/scenario_reasoning/ - Evaluates what-if events and policy changes.
"""
from typing import Dict, Any, List


class ScenarioReasoningEngine:
    """Simulates the impact of business policy changes, tax hikes, or supply disruptions."""

    def evaluate_what_if(
        self,
        base_metrics: Dict[str, float],
        scenario_adjustments: Dict[str, float]
    ) -> Dict[str, Any]:
        """Calculates adjustments on baseline metrics and lists primary impact vectors."""
        adjusted_metrics = base_metrics.copy()
        impact_vectors = []

        # Apply adjustments
        for key, multiplier in scenario_adjustments.items():
            if key in adjusted_metrics:
                old_val = adjusted_metrics[key]
                new_val = old_val * multiplier
                adjusted_metrics[key] = round(new_val, 2)
                diff = new_val - old_val
                impact_vectors.append({
                    "metric": key,
                    "adjustment_applied": f"{multiplier}x",
                    "absolute_change": round(diff, 2),
                    "percentage_change": f"{round((multiplier - 1) * 100, 2)}%"
                })

        # Infer financial implications
        has_tax_increase = scenario_adjustments.get("tax_rate", 1.0) > 1.0
        has_revenue_decrease = scenario_adjustments.get("revenue", 1.0) < 1.0

        risk_rating = "low"
        if has_tax_increase and has_revenue_decrease:
            risk_rating = "critical"
        elif has_tax_increase or has_revenue_decrease:
            risk_rating = "medium"

        return {
            "baseline": base_metrics,
            "adjusted": adjusted_metrics,
            "impact_vectors": impact_vectors,
            "aggregate_risk_rating": risk_rating
        }
