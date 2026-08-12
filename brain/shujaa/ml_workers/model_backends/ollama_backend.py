"""
Ollama backend - the default, matches the behavior every worker had
hardcoded before this abstraction existed. Talks to Ollama's native
/api/generate endpoint (not the OpenAI-compatible one Ollama also exposes -
staying on the native endpoint here keeps this backend's behavior identical
to what was already tested and running).
"""
import os
import httpx

from .base import ModelBackend, GenerateResult, ModelBackendError

# Real fix: without keep_alive, Ollama unloads the model from memory after
# its 5-minute idle default, so every call after a lull re-pays the full
# cold-load (~50s for a 7B model on CPU) on top of inference. Pinning
# keep_alive keeps the model resident between calls. Env-configurable so
# prod can shorten it if memory-constrained. "-1" keeps it loaded forever.
OLLAMA_KEEP_ALIVE = os.getenv("OLLAMA_KEEP_ALIVE", "30m")


class OllamaBackend(ModelBackend):
    def __init__(self, base_url: str, model: str):
        self.base_url = base_url.rstrip("/")
        self.model    = model

    @property
    def name(self) -> str:
        return "ollama"

    async def generate(
        self,
        prompt:       str,
        system:       str = "",
        max_tokens:   int = 512,
        temperature:  float = 0.1,
        json_mode:    bool = False,
        stop:         list[str] | None = None,
        timeout_secs: float = 30.0,
    ) -> GenerateResult:
        payload = {
            "model":      self.model,
            "prompt":     prompt,
            "system":     system,
            "stream":     False,
            "keep_alive": OLLAMA_KEEP_ALIVE,
            "options": {
                "temperature": temperature,
                "num_predict":  max_tokens,
            },
        }
        if json_mode:
            payload["format"] = "json"
        if stop:
            payload["options"]["stop"] = stop

        try:
            async with httpx.AsyncClient(timeout=timeout_secs) as client:
                r = await client.post(f"{self.base_url}/api/generate", json=payload)
                r.raise_for_status()
                data = r.json()
        except httpx.TimeoutException as e:
            raise ModelBackendError(f"ollama timeout after {timeout_secs}s") from e
        except httpx.HTTPStatusError as e:
            raise ModelBackendError(f"ollama http error: {e}") from e
        except httpx.HTTPError as e:
            raise ModelBackendError(f"ollama connection error: {e}") from e

        text = data.get("response", "").strip()
        return GenerateResult(
            text=text,
            model_version=data.get("model", self.model),
            tokens_used=data.get("eval_count", 0),
        )

    async def health(self) -> bool:
        try:
            async with httpx.AsyncClient(timeout=3.0) as client:
                r = await client.get(f"{self.base_url}/api/tags")
                return r.status_code == 200
        except Exception:
            return False
