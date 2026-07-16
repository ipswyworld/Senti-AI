"""
cognitive_modes/research/ - Evidence-backed, facts-checking, and deep evaluation mode.
"""
from typing import Dict, Any


class ResearchModeHandler:
    """Configures the cognitive cycle for detailed cross-referencing and verification."""

    def __init__(self):
        self.mode_name = "research"
        self.default_temperature = 0.3
        self.max_tokens = 1024

    def configure_request(self, query: str, context: str = "") -> Dict[str, Any]:
        """Modifies parameters to request exhaustive evidence citations and logical chains."""
        system_suffix = (
            "Examine all facts exhaustively. Highlight assumptions, cite sources and evidence "
            "where possible, and flag any conflicting information or uncertainty. "
            "Show your step-by-step reasoning clearly before making conclusions."
        )
        return {
            "temperature": self.default_temperature,
            "max_tokens": self.max_tokens,
            "system_prompt_suffix": system_suffix,
            "query": query,
            "context": f"[Research Mode Enabled]\n{context}".strip()
        }
