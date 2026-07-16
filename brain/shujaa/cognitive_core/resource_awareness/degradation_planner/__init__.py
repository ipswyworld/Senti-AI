"""
resource_awareness/degradation_planner/ - Proposes safe fallback configurations during load spikes.
"""
from typing import Dict, Any


class DegradationPlanner:
    """Modifies execution parameters dynamically to preserve response availability under constraint."""

    def compute_degradation_profile(self, resource_load: float, budget_remaining: float) -> Dict[str, Any]:
        """Maps system constraints to reduced capability/search profiles."""
        recommendations = {
            "skip_reflection": False,
            "cognitive_mode_override": None,
            "reduced_search_depth": False,
            "top_k_override": 3
        }

        # Resource-based degradation
        if resource_load >= 0.90:
            # Critical load: skip reflection and switch to fast mode
            recommendations["skip_reflection"] = True
            recommendations["cognitive_mode_override"] = "fast"
            recommendations["reduced_search_depth"] = True
            recommendations["top_k_override"] = 1
        elif resource_load >= 0.75:
            # Medium load: skip reflection, reduce search top_k
            recommendations["skip_reflection"] = True
            recommendations["top_k_override"] = 2

        # Budget-based degradation
        if budget_remaining <= 0.05:  # Critical budget remaining
            recommendations["cognitive_mode_override"] = "fast"
            recommendations["skip_reflection"] = True

        return recommendations
