"""
capability_awareness/model_availability/ - Checks and monitors the availability,
latency, and health of LLM/reasoning model backends configured in the system.
"""
import os
import time
import httpx
from typing import Dict, List, Any
import sys
from pathlib import Path

# Add brain/shujaa path to sys.path if not present for sibling imports
_SHUJAA_DIR = Path(__file__).parent.parent.parent.parent
if str(_SHUJAA_DIR) not in sys.path:
    sys.path.insert(0, str(_SHUJAA_DIR))

import adapters


class ModelAvailabilityManager:
    """Monitors the active LLM backend's health, latency, and available models."""

    def __init__(self):
        self.backend = adapters.get_backend()
        self.model_name = os.getenv("SENTI_MODEL", "senti-shujaa")

    async def check_availability(self) -> Dict[str, Any]:
        """Checks if the configured LLM backend is available and measures response latency."""
        start_time = time.time()
        available = False
        details = {}
        try:
            if isinstance(self.backend, adapters.OllamaBackend):
                # Query Ollama's available models
                async with httpx.AsyncClient() as client:
                    resp = await client.get(f"{self.backend.base_url}/api/tags", timeout=5.0)
                    if resp.status_code == 200:
                        models = resp.json().get("models", [])
                        model_names = [m["name"] for m in models]
                        # Configured model is available if it exists or matches prefix
                        available = (
                            self.model_name in model_names
                            or any(self.model_name in name for name in model_names)
                            or len(model_names) > 0  # Fallback if any model exists
                        )
                        details = {
                            "backend_type": "ollama",
                            "available_models": model_names,
                            "url": self.backend.base_url,
                            "configured_model_found": self.model_name in model_names,
                        }
            elif isinstance(self.backend, adapters.OpenAICompatibleBackend):
                # Query OpenAI compatible models endpoint
                async with httpx.AsyncClient() as client:
                    headers = {}
                    if self.backend.api_key:
                        headers["Authorization"] = f"Bearer {self.backend.api_key}"
                    resp = await client.get(f"{self.backend.base_url}/models", headers=headers, timeout=5.0)
                    if resp.status_code == 200:
                        models = resp.json().get("data", [])
                        model_ids = [m["id"] for m in models]
                        available = self.model_name in model_ids or len(model_ids) > 0
                        details = {
                            "backend_type": "openai_compatible",
                            "available_models": model_ids,
                            "url": self.backend.base_url,
                            "configured_model_found": self.model_name in model_ids,
                        }
            else:
                # Generic fallback if a custom backend is registered
                available = True
                details = {"backend_type": "unknown", "configured_model": self.model_name}
        except Exception as e:
            available = False
            details = {"error": str(e), "backend_type": type(self.backend).__name__}

        latency = time.time() - start_time
        return {
            "available": available,
            "latency_secs": latency if available else None,
            "configured_model": self.model_name,
            "details": details,
        }

    async def list_available_models(self) -> List[str]:
        """Returns the list of available model tags from the active backend."""
        status = await self.check_availability()
        return status.get("details", {}).get("available_models", [self.model_name])
