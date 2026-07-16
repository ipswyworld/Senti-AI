"""
cognitive_modes/creative/ - Explanatory, exploratory, and higher-entropy mode.
"""
from typing import Dict, Any


class CreativeModeHandler:
    """Configures the cognitive cycle for brainstorming and alternative scenario generation."""

    def __init__(self):
        self.mode_name = "creative"
        self.default_temperature = 0.8
        self.max_tokens = 1024

    def configure_request(self, query: str, context: str = "") -> Dict[str, Any]:
        """Modifies parameters to allow high temperature and divergent exploration."""
        system_suffix = (
            "Explore multiple angles, brainstorm creative possibilities, and think "
            "outside the box. Provide rich context and descriptive metaphors where helpful."
        )
        return {
            "temperature": self.default_temperature,
            "max_tokens": self.max_tokens,
            "system_prompt_suffix": system_suffix,
            "query": query,
            "context": f"[Creative Mode Enabled]\n{context}".strip()
        }
