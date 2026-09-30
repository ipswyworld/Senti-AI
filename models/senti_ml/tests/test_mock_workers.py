"""
Guard tests for the auxiliary mock workers in tools/generators/excel_generator.py.

That file used to start seven fake services on every launch (ports 8300, 8302-8307) which answered
with fabricated results, including aml_status "clear", stress_test_result "compliant" and
sasra_compliance "satisfactory". Port 8300 is the real fee engine's port. They are now off unless
SENTI_ENABLE_MOCK_WORKERS=1 AND APP_ENV is development/testing, and every canned response is labelled.

Run:  pytest models/senti_ml/tests/test_mock_workers.py -v
"""
import asyncio
import importlib.util
from pathlib import Path

import pytest
from fastapi.testclient import TestClient

MODULE = Path(__file__).resolve().parents[1] / "tools" / "generators" / "excel_generator.py"


@pytest.fixture(scope="module")
def gen():
    spec = importlib.util.spec_from_file_location("_excel_generator_under_test", MODULE)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


@pytest.fixture
def clean_env(monkeypatch):
    monkeypatch.delenv("SENTI_ENABLE_MOCK_WORKERS", raising=False)
    monkeypatch.delenv("APP_ENV", raising=False)
    return monkeypatch


# ---------------- opt-in gating ----------------
def test_off_by_default(gen, clean_env):
    assert gen.mock_workers_enabled() is False


def test_flag_alone_in_development_enables(gen, clean_env):
    clean_env.setenv("SENTI_ENABLE_MOCK_WORKERS", "1")          # APP_ENV unset means development
    assert gen.mock_workers_enabled() is True


@pytest.mark.parametrize("env", ["development", "testing"])
def test_enabled_in_dev_and_test(gen, clean_env, env):
    clean_env.setenv("SENTI_ENABLE_MOCK_WORKERS", "1")
    clean_env.setenv("APP_ENV", env)
    assert gen.mock_workers_enabled() is True


@pytest.mark.parametrize("env", ["production", "staging", "prod", ""])
def test_never_enabled_outside_dev_even_with_the_flag(gen, clean_env, env):
    clean_env.setenv("SENTI_ENABLE_MOCK_WORKERS", "1")
    clean_env.setenv("APP_ENV", env)
    assert gen.mock_workers_enabled() is False


@pytest.mark.parametrize("value", ["true", "yes", "0", "", "on"])
def test_only_the_exact_value_1_opts_in(gen, clean_env, value):
    clean_env.setenv("SENTI_ENABLE_MOCK_WORKERS", value)
    assert gen.mock_workers_enabled() is False


def test_startup_launches_nothing_by_default(gen, clean_env):
    started = []
    clean_env.setattr(gen, "start_aux_server", lambda port, app: started.append(port))
    asyncio.run(gen.startup_event())
    assert started == []


def test_startup_launches_all_seven_when_opted_in(gen, clean_env):
    started = []
    clean_env.setattr(gen, "start_aux_server", lambda port, app: started.append(port))
    clean_env.setenv("SENTI_ENABLE_MOCK_WORKERS", "1")
    clean_env.setenv("APP_ENV", "development")
    asyncio.run(gen.startup_event())
    assert sorted(started) == [8300, 8302, 8303, 8304, 8305, 8306, 8307]


def test_startup_launches_nothing_in_production_even_with_the_flag(gen, clean_env):
    started = []
    clean_env.setattr(gen, "start_aux_server", lambda port, app: started.append(port))
    clean_env.setenv("SENTI_ENABLE_MOCK_WORKERS", "1")
    clean_env.setenv("APP_ENV", "production")
    asyncio.run(gen.startup_event())
    assert started == []


# ---------------- every canned answer is labelled ----------------
@pytest.mark.parametrize("port,field", [
    (8304, "stress_test_result"),      # banking: "compliant"
    (8306, "sasra_compliance"),        # sacco: "satisfactory"
    (8307, "aml_status"),              # audit: "clear"
    (8303, "extracted_fields"),        # document: invented invoice
    (8302, "results"),                 # knowledge: invented citation
    (8305, "combined_ratio"),          # insurance
])
def test_canned_responses_are_labelled_mock(gen, port, field):
    body = TestClient(gen.aux_apps[port]).post("/anything/at/all", json={}).json()
    assert field in body
    assert body["_mock"] is True
    assert "NOT real data" in body["_mock_notice"]


def test_real_calculation_path_is_not_labelled_but_other_paths_are(gen):
    app = gen.create_aux_app("T", lambda path, req: {"v": 1}, real_paths=("real",))
    client = TestClient(app)
    assert client.post("/real", json={}).json() == {"v": 1}
    assert client.post("/other", json={}).json()["_mock"] is True


def test_analytics_registers_its_real_paths_as_unlabelled(gen):
    # respond_analytics runs the genuine calculator on these two paths; everything else is canned.
    body = TestClient(gen.aux_apps[8300]).post("/some/other/metric", json={}).json()
    assert body["_mock"] is True and body["value"] == 182400.0


# ---------------- the mutable-default fix ----------------
def test_request_without_a_body_still_works(gen):
    r = TestClient(gen.aux_apps[8307]).post("/checks/x")           # no JSON body at all
    assert r.status_code == 200 and r.json()["_mock"] is True


def test_bodies_are_not_shared_between_requests(gen):
    seen = []
    app = gen.create_aux_app("T", lambda path, req: (seen.append(req), {"ok": True})[1])
    client = TestClient(app)
    client.post("/a", json={"x": 1})
    client.post("/b")
    assert seen == [{"x": 1}, {}]
