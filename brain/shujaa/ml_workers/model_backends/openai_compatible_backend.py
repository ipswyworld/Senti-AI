"""
OpenAI-compatible backend - the actual "plug and play beyond Ollama" piece.
Speaks the /chat/completions wire format almost every modern serving stack
implements: vLLM, Text Generation Inference (TGI), llama.cpp server's
OpenAI-compat mode, LM Studio, and any hosted OpenAI-compatible proxy
(including real OpenAI/Azure OpenAI, if that's ever wanted for comparison
runs against a trained Shujaa checkpoint). Point MODEL_BACKEND_URL at
whichever of those is running and this backend works unmodified - no new
code needed to add a fifth or sixth serving option, only a base_url and a
model name.
"""
import httpx

from .base import ModelBackend, GenerateResult, ModelBackendError


class OpenAICompatibleBackend(ModelBackend):
    def __init__(self, base_url: str, model: str, api_key: str = ""):
        # base_url is expected to already include the API version prefix a
        # given server uses, e.g. "http://localhost:8000/v1" for vLLM/TGI/
        # llama.cpp-server's default, or "https://api.openai.com/v1" for
        # real OpenAI. This backend only ever appends "/chat/completions".
        self.base_url = base_url.rstrip("/")
        self.model    = model
        self.api_key  = api_key

    @property
    def name(self) -> str:
        return "openai_compatible"

    def _headers(self) -> dict:
        headers = {"Content-Type": "application/json"}
        if self.api_key:
            headers["Authorization"] = f"Bearer {self.api_key}"
        return headers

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
        messages = []
        if system:
            messages.append({"role": "system", "content": system})
        messages.append({"role": "user", "content": prompt})

        payload = {
            "model":       self.model,
            "messages":    messages,
            "max_tokens":  max_tokens,
            "temperature": temperature,
        }
        if stop:
            payload["stop"] = stop
        if json_mode:
            # Standard OpenAI-API field; vLLM and TGI both honor it in their
            # OpenAI-compat mode. Servers that don't recognize the field
            # generally just ignore an unknown JSON key rather than erroring
            # - if a specific server rejects it outright, that's a real
            # incompatibility worth surfacing, not silently swallowing here.
            payload["response_format"] = {"type": "json_object"}

        try:
            async with httpx.AsyncClient(timeout=timeout_secs) as client:
                r = await client.post(
                    f"{self.base_url}/chat/completions",
                    json=payload,
                    headers=self._headers(),
                )
                r.raise_for_status()
                data = r.json()
        except httpx.TimeoutException as e:
            raise ModelBackendError(f"openai-compatible backend timeout after {timeout_secs}s") from e
        except httpx.HTTPStatusError as e:
            raise ModelBackendError(f"openai-compatible backend http error: {e}") from e
        except httpx.HTTPError as e:
            raise ModelBackendError(f"openai-compatible backend connection error: {e}") from e

        try:
            choice = data["choices"][0]
            text = choice["message"]["content"].strip()
        except (KeyError, IndexError, AttributeError) as e:
            raise ModelBackendError(f"openai-compatible backend returned unexpected shape: {data}") from e

        usage = data.get("usage", {}) or {}
        return GenerateResult(
            text=text,
            model_version=data.get("model", self.model),
            tokens_used=usage.get("completion_tokens", 0),
        )

    async def health(self) -> bool:
        try:
            async with httpx.AsyncClient(timeout=3.0) as client:
                # /models is the OpenAI-API-standard health-adjacent
                # endpoint every compatible server implements; a plain
                # /health isn't part of the spec so isn't reliable across
                # backends the way /models is.
                r = await client.get(f"{self.base_url}/models", headers=self._headers())
                return r.status_code == 200
        except Exception:
            return False
