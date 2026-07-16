"""
cognitive_modes/fast/ - Low-latency, resource-constrained mode.
"""
from typing import Dict, Any


class FastModeHandler:
    """Configures the cognitive cycle for high-speed, direct responses."""

    def __init__(self):
        self.mode_name = "fast"
        self.default_temperature = 0.1
        self.max_tokens = 256

    def configure_request(self, query: str, context: str = "") -> Dict[str, Any]:
        """Modifies parameters and prompts to encourage a brief, low-overhead output."""
        system_suffix = (
            "Be extremely direct and brief. Provide the answer immediately "
            "without preamble or unnecessary explanation. Keep formatting minimal."
        )
        return {
            "temperature": self.default_temperature,
            "max_tokens": self.max_tokens,
            "system_prompt_suffix": system_suffix,
            "query": query,
            "context": f"[Fast Mode Enabled]\n{context}".strip()
        }
