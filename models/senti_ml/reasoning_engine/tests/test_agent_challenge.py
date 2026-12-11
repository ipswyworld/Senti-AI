"""R-5: the Agent Challenge Loop contract (advisory, refuse on conflict; parallel fan-out; fixed merge order;
claims recorded before they are read; replay uses the log)."""
import random
import threading
import time

import pytest

from models.senti_ml.reasoning_engine.agent_challenge import (
    Claim, ClaimKind, ClaimLogError, InMemoryClaimLog, JsonlClaimLog, adjudicate, challenge, claims_version,
)
from models.senti_ml.reasoning_engine.result import Answer, Clarify, Refused, RefusalCode

ANSWER = Answer(value=1600.0, confidence=0.95, goal="vat_due", formulas=("vat_kenya",))


def agent(kind, conf=0.9, reason="checked", alt=None, delay=0.0):
    def run(inp):
        if delay:
            time.sleep(delay)
        return Claim(agent="ignored-by-registry", kind=kind, confidence=conf, reason=reason, alternative_value=alt)
    return run


def go(agents, log=None, run_id="run-1", threshold=0.8, timeout=5.0):
    return challenge(ANSWER, run_id=run_id, question="VAT on 10,000?", agents=agents,
                     log=log if log is not None else InMemoryClaimLog(), threshold=threshold, timeout_secs=timeout)


def test_agreement_returns_the_answer_unchanged():
    out = go({"tax": agent(ClaimKind.AGREE), "risk": agent(ClaimKind.CAVEAT, reason="large for this business")})
    assert out.result is ANSWER
    assert [c.agent for c in out.claims] == ["risk", "tax"]   # registry names, sorted
    assert not out.replayed


def test_a_confident_dispute_refuses_and_names_the_agent():
    out = go({"tax": agent(ClaimKind.DISPUTE, conf=0.9, reason="zero-rated supply", alt=0.0),
              "risk": agent(ClaimKind.AGREE)})
    r = out.result
    assert isinstance(r, Refused) and r.code is RefusalCode.CHALLENGED
    assert "tax" in r.reason and r.details == ("tax: zero-rated supply",)


def test_a_weak_dispute_is_advisory_and_never_changes_the_number():
    out = go({"tax": agent(ClaimKind.DISPUTE, conf=0.5, alt=0.0)})
    assert out.result is ANSWER and out.result.value == 1600.0
    assert out.claims[0].alternative_value == 0.0     # recorded, never applied


def test_threshold_is_inclusive():
    assert isinstance(adjudicate(ANSWER, (Claim("tax", ClaimKind.DISPUTE, 0.8, "x"),), 0.8), Refused)
    assert adjudicate(ANSWER, (Claim("tax", ClaimKind.DISPUTE, 0.79, "x"),), 0.8) is ANSWER


def test_merge_order_does_not_depend_on_completion_order():
    rnd = random.Random(7)
    versions = set()
    for i in range(8):
        agents = {n: agent(ClaimKind.CAVEAT, reason=n, delay=rnd.random() * 0.03) for n in ["aml", "tax", "fx", "risk"]}
        out = go(agents, run_id=f"r{i}")
        assert [c.agent for c in out.claims] == ["aml", "fx", "risk", "tax"]
        versions.add(out.log_version)
    assert len(versions) == 1


def test_agents_run_in_parallel():
    started, lock = [], threading.Lock()

    def slow(inp):
        with lock:
            started.append(time.monotonic())
        time.sleep(0.2)
        return None
    t0 = time.monotonic()
    go({f"a{i}": slow for i in range(5)})
    assert time.monotonic() - t0 < 0.6          # five 0.2 s agents, not 1.0 s in sequence
    assert max(started) - min(started) < 0.15


def test_replay_reads_the_log_and_never_asks_the_agents_again():
    log = InMemoryClaimLog()
    first = go({"tax": agent(ClaimKind.DISPUTE, conf=0.95, reason="wrong rate")}, log=log)

    def must_not_run(inp):
        raise AssertionError("an agent ran during replay")
    again = go({"tax": must_not_run, "new_agent": must_not_run}, log=log)
    assert again.replayed and again.claims == first.claims and again.log_version == first.log_version
    assert isinstance(again.result, Refused) and again.result == first.result


def test_claims_are_recorded_before_the_result_is_returned():
    log = InMemoryClaimLog()
    out = go({"tax": agent(ClaimKind.AGREE)}, log=log)
    assert log.get("run-1") == (out.log_version, out.claims)


def test_a_failing_agent_is_recorded_and_does_not_block_the_others():
    def broken(inp):
        raise RuntimeError("model unavailable")
    out = go({"broken": broken, "tax": agent(ClaimKind.AGREE)})
    assert out.result is ANSWER
    err = out.claims[0]
    assert err.agent == "broken" and err.kind is ClaimKind.ERROR and "model unavailable" in err.reason


def test_a_hung_agent_times_out_without_holding_the_answer():
    release = threading.Event()

    def hung(inp):
        release.wait(5)
        return None
    t0 = time.monotonic()
    out = go({"hung": hung, "tax": agent(ClaimKind.AGREE)}, timeout=0.3)
    release.set()
    assert time.monotonic() - t0 < 2.0
    assert out.claims[0].agent == "hung" and out.claims[0].kind is ClaimKind.ERROR
    assert out.result is ANSWER


def test_a_non_claim_return_is_an_error_claim():
    out = go({"odd": lambda inp: {"kind": "dispute"}})
    assert out.claims[0].kind is ClaimKind.ERROR


def test_refusals_and_clarifications_pass_through_without_running_agents():
    def must_not_run(inp):
        raise AssertionError("agents must not run on a refusal")
    log = InMemoryClaimLog()
    for r in (Refused("no route", RefusalCode.NO_PLAN), Clarify("Residential or commercial?", ("residential", "commercial"))):
        out = challenge(r, run_id="x", question="q", agents={"tax": must_not_run}, log=log)
        assert out.result is r and out.claims == ()
    assert log.get("x") is None


def test_the_log_is_append_only():
    log = InMemoryClaimLog()
    a = (Claim("tax", ClaimKind.AGREE, 0.9, "ok"),)
    log.put("r", claims_version(a), a)
    log.put("r", claims_version(a), a)            # same claims again: harmless
    b = (Claim("tax", ClaimKind.DISPUTE, 0.9, "changed my mind"),)
    with pytest.raises(ClaimLogError):
        log.put("r", claims_version(b), b)


def test_jsonl_log_survives_a_restart_and_detects_tampering(tmp_path):
    path = tmp_path / "claims.jsonl"
    first = go({"tax": agent(ClaimKind.CAVEAT, reason="check the period")}, log=JsonlClaimLog(path))
    reopened = JsonlClaimLog(path)
    again = go({"tax": lambda inp: (_ for _ in ()).throw(AssertionError("ran"))}, log=reopened)
    assert again.replayed and again.claims == first.claims
    path.write_text(path.read_text(encoding="utf-8").replace("check the period", "edited"), encoding="utf-8")
    with pytest.raises(ClaimLogError):
        JsonlClaimLog(path)


def test_claim_validation_and_round_trip():
    c = Claim("tax", ClaimKind.DISPUTE, 0.9, "rate", alternative_value=0, evidence=("KRA notice",))
    assert Claim.from_dict(c.to_dict()) == c
    for bad in (dict(confidence=1.5), dict(confidence=True), dict(agent=" "), dict(alternative_value=float("nan"))):
        kw = dict(agent="tax", kind=ClaimKind.AGREE, confidence=0.5, reason="r") | bad
        with pytest.raises(ValueError):
            Claim(**kw)
    with pytest.raises(ValueError):
        Claim.from_dict({**c.to_dict(), "extra": 1})


# ---- achallenge: the same contract for coroutine agents (the live worker's async model backend) ----------------

import asyncio  # noqa: E402

from models.senti_ml.reasoning_engine.agent_challenge import achallenge  # noqa: E402


def aagent(kind, conf=0.9, reason="checked", alt=None, delay=0.0):
    async def run(inp):
        if delay:
            await asyncio.sleep(delay)
        return Claim(agent="ignored", kind=kind, confidence=conf, reason=reason, alternative_value=alt)
    return run


def ago(agents, log=None, run_id="run-1", threshold=0.8, timeout=5.0):
    return asyncio.run(achallenge(ANSWER, run_id=run_id, question="VAT on 10,000?", agents=agents,
                                  log=log if log is not None else InMemoryClaimLog(), threshold=threshold,
                                  timeout_secs=timeout))


def test_async_dispute_refuses_and_agreement_passes():
    out = ago({"tax": aagent(ClaimKind.DISPUTE, conf=0.95, reason="zero-rated"), "risk": aagent(ClaimKind.AGREE)})
    assert isinstance(out.result, Refused) and out.result.code is RefusalCode.CHALLENGED
    assert [c.agent for c in out.claims] == ["risk", "tax"]
    assert ago({"tax": aagent(ClaimKind.AGREE)}).result is ANSWER


def test_async_agents_run_concurrently_and_merge_in_name_order():
    agents = {n: aagent(ClaimKind.CAVEAT, reason=n, delay=d) for n, d in [("zeta", 0.0), ("alpha", 0.15), ("mid", 0.05)]}
    t0 = time.monotonic()
    out = ago(agents)
    assert time.monotonic() - t0 < 0.4
    assert [c.agent for c in out.claims] == ["alpha", "mid", "zeta"]


def test_async_hang_and_failure_are_error_claims_and_never_block():
    async def hung(inp):
        await asyncio.sleep(10)

    async def broken(inp):
        raise RuntimeError("model unavailable")
    t0 = time.monotonic()
    out = ago({"hung": hung, "broken": broken, "tax": aagent(ClaimKind.AGREE)}, timeout=0.2)
    assert time.monotonic() - t0 < 1.5
    kinds = {c.agent: c.kind for c in out.claims}
    assert kinds == {"broken": ClaimKind.ERROR, "hung": ClaimKind.ERROR, "tax": ClaimKind.AGREE}
    assert out.result is ANSWER


def test_async_replay_reads_the_sync_log_and_the_versions_match():
    log = InMemoryClaimLog()
    first = go({"tax": agent(ClaimKind.DISPUTE, conf=0.9, reason="wrong rate")}, log=log)

    async def must_not_run(inp):
        raise AssertionError("an agent ran during replay")
    again = ago({"tax": must_not_run}, log=log)
    assert again.replayed and again.claims == first.claims and again.result == first.result
    # the same claims produce the same version whichever path recorded them
    assert ago({"tax": aagent(ClaimKind.DISPUTE, conf=0.9, reason="wrong rate")}, run_id="other").log_version \
        == first.log_version


def test_async_refusal_passes_through():
    r = Refused("no route", RefusalCode.NO_PLAN)
    out = asyncio.run(achallenge(r, run_id="x", question="q", agents={"tax": aagent(ClaimKind.AGREE)},
                                 log=InMemoryClaimLog()))
    assert out.result is r and out.claims == ()
