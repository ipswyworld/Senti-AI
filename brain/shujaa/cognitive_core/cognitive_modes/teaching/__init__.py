"""
cognitive_modes/teaching/ - Educational, conceptual, and pedagogical explanations mode.
"""
from typing import Dict, Any


class TeachingModeHandler:
    """Configures the cognitive cycle to explain concepts in a pedagogical and simple manner."""

    def __init__(self):
        self.mode_name = "teaching"
        self.default_temperature = 0.5
        self.max_tokens = 768

    def configure_request(self, query: str, context: str = "") -> Dict[str, Any]:
        """Modifies parameters to structure the output with definitions, examples, and summaries."""
        system_suffix = (
            "Explain the concepts step-by-step for a learner. Avoid overly complex jargon "
            "where possible, or define terms clearly when introduced. Use simple analogies, "
            "provide a worked example, and conclude with a quick summary."
        )
        return {
            "temperature": self.default_temperature,
            "max_tokens": self.max_tokens,
            "system_prompt_suffix": system_suffix,
            "query": query,
            "context": f"[Teaching Mode Enabled]\n{context}".strip()
        }
