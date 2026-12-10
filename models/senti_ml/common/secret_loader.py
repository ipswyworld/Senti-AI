"""Secret loading for the Python services (A-06), the same contract as the gateway's core/api/src/secrets/.

``SECRETS_PROVIDER`` selects the source (default ``env``, the behaviour before A-06):

* ``env``   - process environment (``.env`` via python-dotenv where a service loads it).
* ``file``  - one file per secret in ``SECRETS_DIR`` (default ``/run/secrets``): Docker / Kubernetes secrets,
  named ``NAME`` or ``name``.
* ``gcp``   - Google Secret Manager REST API with the GCE/GKE metadata-server token. Secret id is
  ``GCP_SECRET_PREFIX + NAME``, project from ``GCP_PROJECT_ID`` / ``GOOGLE_CLOUD_PROJECT`` or the metadata server.
* ``vault`` - HashiCorp Vault KV v2 document ``VAULT_MOUNT_PATH``/``VAULT_SECRET_PATH`` (default ``secret``/``senti``)
  whose keys are the secret names. Auth: ``VAULT_TOKEN``, ``VAULT_TOKEN_FILE`` or Kubernetes auth (``VAULT_K8S_ROLE``).

Whatever the provider, ``<NAME>_FILE`` wins when set. A secret the provider does not have falls back to the plain
environment (the development fallback).

Production (``APP_ENV=production``): ``SECRETS_PROVIDER=env`` is refused unless ``ALLOW_ENV_SECRETS=1``, a
``.env.example`` placeholder value is refused, and an unreachable provider is fatal. Values are never logged.

Usage::

    from senti_ml.common.secret_loader import get_secret
    LEDGER_SERVICE_ACCOUNT_KEY = get_secret("LEDGER_SERVICE_ACCOUNT_KEY")
"""
from __future__ import annotations

import base64
import logging
import os
import threading
from pathlib import Path
from typing import Callable, Dict, Mapping, Optional

logger = logging.getLogger("senti_ml.secrets")

PROVIDERS = {"env": "env", "": "env", "file": "file", "files": "file", "docker": "file",
             "gcp": "gcp", "gsm": "gcp", "google": "gcp", "vault": "vault", "hashicorp": "vault"}

_PLACEHOLDER_VALUES = {
    "changeme", "change_me", "change-me", "change_me_csrf_secret", "replace_me", "replaceme", "todo", "xxx",
    "placeholder", "secret", "password", "senti_dev_password",
}


class SecretsError(RuntimeError):
    """Secret loading failed. The message names secrets, never their values."""


def _env() -> Mapping[str, str]:
    return os.environ


def is_production(env: Mapping[str, str] | None = None) -> bool:
    env = _env() if env is None else env
    return env.get("APP_ENV", "development").strip().lower() in ("production", "prod")


def provider_name(env: Mapping[str, str] | None = None) -> str:
    env = _env() if env is None else env
    raw = env.get("SECRETS_PROVIDER", "").strip().lower()
    if raw not in PROVIDERS:
        raise SecretsError(f"SECRETS_PROVIDER `{raw}` is not supported (use env, file, gcp or vault)")
    return PROVIDERS[raw]


def _truthy(v: Optional[str]) -> bool:
    return (v or "").strip().lower() in ("1", "true", "yes")


def check_production_guard(env: Mapping[str, str] | None = None) -> None:
    env = _env() if env is None else env
    if is_production(env) and provider_name(env) == "env" and not _truthy(env.get("ALLOW_ENV_SECRETS")):
        raise SecretsError(
            "APP_ENV=production with SECRETS_PROVIDER=env: production secrets must come from a secret manager. "
            "Set SECRETS_PROVIDER to file, gcp or vault, or ALLOW_ENV_SECRETS=1 if the platform injects "
            "secret-manager values as environment variables."
        )


def is_placeholder(value: str) -> bool:
    v = (value or "").strip().lower()
    if not v:
        return False
    if v in _PLACEHOLDER_VALUES:
        return True
    if "your_" in v and ("_here" in v or "_or_more" in v):
        return True
    return v.startswith(("change_me", "changeme", "replace_me")) or "<your" in v


def read_secret_file(path: Path) -> str:
    # Bytes, not text mode: no newline translation, so only one real trailing newline is stripped.
    raw = Path(path).read_bytes().decode("utf-8")
    if raw.endswith("\r\n"):
        return raw[:-2]
    if raw.endswith("\n"):
        return raw[:-1]
    return raw


# -- providers -------------------------------------------------------------------------------------------------

def _file_provider(name: str, env: Mapping[str, str]) -> Optional[str]:
    directory = Path(env.get("SECRETS_DIR") or "/run/secrets")
    for candidate in (directory / name, directory / name.lower()):
        if candidate.is_file():
            return read_secret_file(candidate)
    return None


_METADATA = "http://metadata.google.internal/computeMetadata/v1"


def _gcp_provider(name: str, env: Mapping[str, str]) -> Optional[str]:
    import httpx

    headers = {"Metadata-Flavor": "Google"}
    try:
        tok = httpx.get(f"{_METADATA}/instance/service-accounts/default/token", headers=headers, timeout=2.0)
        tok.raise_for_status()
        token = tok.json()["access_token"]
        project = env.get("GCP_PROJECT_ID") or env.get("GOOGLE_CLOUD_PROJECT")
        if not project or project == "local":
            project = httpx.get(f"{_METADATA}/project/project-id", headers=headers, timeout=2.0).text
    except Exception as e:  # noqa: BLE001 - reported without detail that could carry a token
        raise SecretsError(f"gcp: metadata server unavailable ({type(e).__name__})") from None
    secret_id = f"{env.get('GCP_SECRET_PREFIX', '')}{name}"
    version = env.get("GCP_SECRET_VERSION") or "latest"
    url = f"https://secretmanager.googleapis.com/v1/projects/{project}/secrets/{secret_id}/versions/{version}:access"
    try:
        resp = httpx.get(url, headers={"Authorization": f"Bearer {token}"}, timeout=5.0)
    except Exception as e:  # noqa: BLE001
        raise SecretsError(f"gcp: request for secret {secret_id} failed ({type(e).__name__})") from None
    if resp.status_code == 404:
        return None
    if resp.status_code >= 400:
        raise SecretsError(f"gcp: secret {secret_id} returned {resp.status_code}")
    return base64.b64decode(resp.json()["payload"]["data"]).decode("utf-8")


def _vault_token(addr: str, headers: Dict[str, str], env: Mapping[str, str]) -> str:
    import httpx

    if env.get("VAULT_TOKEN"):
        return env["VAULT_TOKEN"]
    if env.get("VAULT_TOKEN_FILE"):
        return read_secret_file(Path(env["VAULT_TOKEN_FILE"])).strip()
    role = env.get("VAULT_K8S_ROLE")
    if not role:
        raise SecretsError("vault: no credentials (set VAULT_TOKEN, VAULT_TOKEN_FILE or VAULT_K8S_ROLE)")
    jwt_path = env.get("VAULT_K8S_TOKEN_PATH") or "/var/run/secrets/kubernetes.io/serviceaccount/token"
    jwt = read_secret_file(Path(jwt_path)).strip()
    mount = env.get("VAULT_K8S_MOUNT") or "kubernetes"
    resp = httpx.post(f"{addr}/v1/auth/{mount}/login", json={"role": role, "jwt": jwt}, headers=headers, timeout=5.0)
    if resp.status_code >= 400:
        raise SecretsError(f"vault: Kubernetes login returned {resp.status_code}")
    return resp.json()["auth"]["client_token"]


def _vault_document(env: Mapping[str, str]) -> Dict[str, str]:
    import httpx

    addr = (env.get("VAULT_ADDR") or "").rstrip("/")
    if not addr:
        raise SecretsError("vault: VAULT_ADDR is not set")
    headers: Dict[str, str] = {}
    if env.get("VAULT_NAMESPACE"):
        headers["X-Vault-Namespace"] = env["VAULT_NAMESPACE"]
    mount = (env.get("VAULT_MOUNT_PATH") or "secret").strip("/")
    path = (env.get("VAULT_SECRET_PATH") or "senti").strip("/")
    try:
        token = _vault_token(addr, headers, env)
        resp = httpx.get(f"{addr}/v1/{mount}/data/{path}", headers={**headers, "X-Vault-Token": token}, timeout=5.0)
    except SecretsError:
        raise
    except Exception as e:  # noqa: BLE001
        raise SecretsError(f"vault: read of {mount}/{path} failed ({type(e).__name__})") from None
    if resp.status_code >= 400:
        raise SecretsError(f"vault: read of {mount}/{path} returned {resp.status_code}")
    data = resp.json().get("data", {}).get("data", {})
    return {k: v for k, v in data.items() if isinstance(v, str)}


# -- public API ------------------------------------------------------------------------------------------------

class SecretLoader:
    """Resolves secrets with ``<NAME>_FILE`` > provider > environment precedence. Thread safe, caches values."""

    def __init__(self, env: Mapping[str, str] | None = None,
                 fetchers: Optional[Dict[str, Callable[[str, Mapping[str, str]], Optional[str]]]] = None):
        self._env_override = env
        self._lock = threading.Lock()
        self._cache: Dict[str, Optional[str]] = {}
        self._vault_doc: Optional[Dict[str, str]] = None
        self._fetchers = fetchers or {}

    @property
    def env(self) -> Mapping[str, str]:
        return self._env_override if self._env_override is not None else _env()

    def _from_provider(self, name: str, provider: str) -> Optional[str]:
        env = self.env
        if provider in self._fetchers:
            return self._fetchers[provider](name, env)
        if provider == "file":
            return _file_provider(name, env)
        if provider == "gcp":
            return _gcp_provider(name, env)
        if provider == "vault":
            if self._vault_doc is None:
                self._vault_doc = _vault_document(env)
            return self._vault_doc.get(name)
        return None

    def get(self, name: str, default: str = "") -> str:
        with self._lock:
            if name in self._cache:
                cached = self._cache[name]
                return default if cached is None else cached
            value = self._resolve(name)
            self._cache[name] = value
            return default if value is None else value

    def _resolve(self, name: str) -> Optional[str]:
        env = self.env
        check_production_guard(env)
        prod = is_production(env)
        provider = provider_name(env)

        value: Optional[str] = None
        source = "env"
        file_var = env.get(f"{name}_FILE")
        if file_var:
            try:
                value, source = read_secret_file(Path(file_var)), "_FILE"
            except OSError as e:
                raise SecretsError(f"{name}_FILE is set but the file cannot be read ({type(e).__name__})") from None
        elif provider != "env":
            try:
                value = self._from_provider(name, provider)
                source = provider
            except SecretsError as e:
                if prod:
                    raise
                logger.warning("%s; falling back to the environment for %s (development only)", e, name)
                value = None
            if not value:
                value = None
                if env.get(name):
                    logger.warning("%s not found in provider %s; using the environment value", name, provider)
        if value is None:
            value = env.get(name) or None
            source = "env"

        if value is not None and is_placeholder(value):
            if prod:
                raise SecretsError(f"{name} holds a placeholder value from .env.example, not a real secret")
            logger.warning("%s holds a placeholder value (refused in production)", name)
        if value is not None:
            logger.debug("secret %s loaded from %s", name, source)
        return value

    def clear(self) -> None:
        with self._lock:
            self._cache.clear()
            self._vault_doc = None


_default = SecretLoader()


def get_secret(name: str, default: str = "") -> str:
    """Resolve one secret with the process-wide loader (see module docstring)."""
    return _default.get(name, default)


def require_secret(name: str) -> str:
    """Like get_secret, but in production a missing secret raises instead of returning ''."""
    value = _default.get(name, "")
    if not value and is_production():
        raise SecretsError(f"required secret {name} is missing")
    return value
