"""Unit tests for senti_ml.common.secret_loader (A-06). No network: remote providers are replaced by fakes.

Run:  pytest models/senti_ml/tests/test_secret_loader.py -v
"""
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))  # models/ -> import senti_ml

from senti_ml.common.secret_loader import (  # noqa: E402
    SecretLoader,
    SecretsError,
    check_production_guard,
    is_placeholder,
    provider_name,
)


def test_provider_selection_defaults_to_env():
    assert provider_name({}) == "env"
    assert provider_name({"SECRETS_PROVIDER": "FILE"}) == "file"
    assert provider_name({"SECRETS_PROVIDER": "gcp"}) == "gcp"
    assert provider_name({"SECRETS_PROVIDER": "vault"}) == "vault"
    with pytest.raises(SecretsError):
        provider_name({"SECRETS_PROVIDER": "aws"})


def test_env_provider_is_current_behaviour():
    loader = SecretLoader(env={"LEDGER_SERVICE_ACCOUNT_KEY": "k-123456"})
    assert loader.get("LEDGER_SERVICE_ACCOUNT_KEY") == "k-123456"
    assert loader.get("MISSING", "fallback") == "fallback"


def test_production_guard():
    with pytest.raises(SecretsError):
        check_production_guard({"APP_ENV": "production"})
    check_production_guard({"APP_ENV": "production", "ALLOW_ENV_SECRETS": "1"})
    check_production_guard({"APP_ENV": "production", "SECRETS_PROVIDER": "file"})
    check_production_guard({"APP_ENV": "testing"})
    with pytest.raises(SecretsError):
        SecretLoader(env={"APP_ENV": "production", "X": "y"}).get("X")


def test_placeholders():
    assert is_placeholder("your_ledger_service_account_key_here")
    assert is_placeholder("change_me_csrf_secret")
    assert not is_placeholder("a8f3c1d9e7b6")
    env = {"APP_ENV": "production", "ALLOW_ENV_SECRETS": "1",
           "LEDGER_SERVICE_ACCOUNT_KEY": "your_ledger_service_account_key_here"}
    with pytest.raises(SecretsError) as exc:
        SecretLoader(env=env).get("LEDGER_SERVICE_ACCOUNT_KEY")
    assert "your_ledger" not in str(exc.value)
    # Outside production a placeholder is only a warning.
    dev = {"LEDGER_SERVICE_ACCOUNT_KEY": "your_ledger_service_account_key_here"}
    assert SecretLoader(env=dev).get("LEDGER_SERVICE_ACCOUNT_KEY") == "your_ledger_service_account_key_here"


def test_file_provider_and_file_var(tmp_path):
    # Bytes, not text: on Windows write_text would turn "\n" into "\r\n".
    (tmp_path / "LEDGER_SERVICE_ACCOUNT_KEY").write_bytes(b"from-dir\n")
    (tmp_path / "sendgrid_api_key").write_text("lower-from-dir", encoding="utf-8")
    custom = tmp_path / "custom"
    custom.write_bytes(b"from-file-var\r\n")
    env = {"SECRETS_PROVIDER": "file", "SECRETS_DIR": str(tmp_path),
           "WHATSAPP_TOKEN_FILE": str(custom), "AT_API_KEY": "env-fallback"}
    loader = SecretLoader(env=env)
    assert loader.get("LEDGER_SERVICE_ACCOUNT_KEY") == "from-dir"
    assert loader.get("SENDGRID_API_KEY") == "lower-from-dir"
    assert loader.get("WHATSAPP_TOKEN") == "from-file-var"
    assert loader.get("AT_API_KEY") == "env-fallback"

    with pytest.raises(SecretsError):
        SecretLoader(env={"X_FILE": str(tmp_path / "nope")}).get("X")


def test_file_var_works_with_env_provider(tmp_path):
    f = tmp_path / "k"
    f.write_text("docker-secret", encoding="utf-8")
    loader = SecretLoader(env={"LEDGER_SERVICE_ACCOUNT_KEY_FILE": str(f), "LEDGER_SERVICE_ACCOUNT_KEY": "env"})
    assert loader.get("LEDGER_SERVICE_ACCOUNT_KEY") == "docker-secret"


def test_remote_provider_precedence_and_failures():
    calls = []

    def fake_vault(name, env):
        calls.append(name)
        return {"LEDGER_SERVICE_ACCOUNT_KEY": "from-vault"}.get(name)

    env = {"SECRETS_PROVIDER": "vault", "LEDGER_SERVICE_ACCOUNT_KEY": "from-env", "AT_API_KEY": "env-only"}
    loader = SecretLoader(env=env, fetchers={"vault": fake_vault})
    assert loader.get("LEDGER_SERVICE_ACCOUNT_KEY") == "from-vault"
    assert loader.get("LEDGER_SERVICE_ACCOUNT_KEY") == "from-vault"  # cached
    assert calls.count("LEDGER_SERVICE_ACCOUNT_KEY") == 1
    assert loader.get("AT_API_KEY") == "env-only"

    def broken(name, env):
        raise SecretsError("vault: read of secret/senti returned 503")

    dev = SecretLoader(env={"SECRETS_PROVIDER": "vault", "K": "env-value"}, fetchers={"vault": broken})
    assert dev.get("K") == "env-value"  # development falls back
    prod = SecretLoader(env={"SECRETS_PROVIDER": "vault", "APP_ENV": "production", "K": "v"},
                        fetchers={"vault": broken})
    with pytest.raises(SecretsError):
        prod.get("K")
