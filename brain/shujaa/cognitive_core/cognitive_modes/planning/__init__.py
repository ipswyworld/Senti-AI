"""
cognitive_modes/planning/ - Structured planning, breakdown, and execution framing mode.
"""
from typing import Dict, Any


class PlanningModeHandler:
    """Configures the cognitive cycle for detailed goal decomposition and ordering."""

    def __init__(self):
        self.mode_name = "planning"
        self.default_temperature = 0.2
        self.max_tokens = 768

    def configure_request(self, query: str, context: str = "") -> Dict[str, Any]:
        """Modifies parameters to structure the output as an ordered task list."""
        system_suffix = (
            "Break down the query into a logical, sequential plan. Detail dependencies, "
            "potential failure points, and clear criteria for task completion. "
            "Structure the response clearly using nested items or lists."
        )
        return {
            "temperature": self.default_temperature,
            "max_tokens": self.max_tokens,
            "system_prompt_suffix": system_suffix,
            "query": query,
            "context": f"[Planning Mode Enabled]\n{context}".strip()
        }
