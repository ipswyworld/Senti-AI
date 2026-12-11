"""
R-5: the Agent Challenge Loop, operator ``A`` of ``S = D . V . M . A . L``.

Owner decision 2026-12-10, "advisory, refuse on conflict":

* Specialist agents (tax, risk, AML, forecasting, ...) run in PARALLEL over the same frozen state (the answer D
  computed and the facts it used). Nothing they return can change D's number.
* Their claims are MERGED IN A FIXED ORDER (by agent name, never completion order) and written to a versioned
  CLAIM LOG before anything downstream reads them. Replaying a run reads the log; the agents are not asked again.
  That is what makes ``S`` as a whole deterministic even though the agents are LLM-backed (SRE doc v3 caveat):
  a fixed merge order alone is not enough.
* A claim that DISPUTES the value with confidence at or above the threshold turns the result into
  ``Refused(code=CHALLENGED)``, naming the agents and their reasons. Everything else is advisory: the answer is
  returned unchanged and the claims travel beside it as caveats.

Only an :class:`Answer` is challenged. A ``Refused`` or ``Clarify`` from D passes straight through and no agent runs.

An agent is any callable ``(ChallengeInput) -> Claim | None`` (None = nothing to say). An agent that raises is
recorded as an ``ERROR`` claim (with the error text), so a replay reproduces the failure instead of re-running it,
and one failing agent never blocks the others or the answer.
"""

from __future__ import annotations

import asyncio
import hashlib
import json
import math
import threading
import time
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass
from enum import Enum
from numbers import Real
from pathlib import Path
from typing import Awaitable, Callable, Dict, Mapping, Optional, Protocol, Tuple

from .result import Answer, Refused, RefusalCode, Result

DEFAULT_REFUSE_THRESHOLD = 0.8
DEFAULT_TIMEOUT_SECS = 30.0


class ClaimKind(str, Enum):
    AGREE = "agree"        # the agent checked the value and agrees
    CAVEAT = "caveat"      # the value stands, but the user should know something (advisory)
    DISPUTE = "dispute"    # the agent believes the value is wrong
    ERROR = "error"        # the agent failed; recorded so a replay reproduces it


class ClaimLogError(ValueError):
    """Raised when the claim log is asked to do something that would break replay (e.g. rewrite a run)."""


@dataclass(frozen=True)
class Claim:
    agent: str
    kind: ClaimKind
    confidence: float
    reason: str
    alternative_value: Optional[float] = None    # what a disputing agent thinks the value is (never applied)
    evidence: Tuple[str, ...] = ()

    def __post_init__(self) -> None:
        if not isinstance(self.agent, str) or not self.agent.strip():
            raise ValueError("Claim.agent must be a non-empty name")
        if not isinstance(self.kind, ClaimKind):
            object.__setattr__(self, "kind", ClaimKind(self.kind))
        c = self.confidence
        if isinstance(c, bool) or not isinstance(c, Real) or not 0.0 <= float(c) <= 1.0:
            raise ValueError(f"Claim.confidence must be in [0, 1], got {c!r}")
        object.__setattr__(self, "confidence", float(c))
        if not isinstance(self.reason, str):
            raise ValueError("Claim.reason must be text")
        a = self.alternative_value
        if a is not None:
            if isinstance(a, bool) or not isinstance(a, Real) or not math.isfinite(float(a)):
                raise ValueError(f"Claim.alternative_value must be a finite number, got {a!r}")
            object.__setattr__(self, "alternative_value", float(a))
        object.__setattr__(self, "evidence", tuple(str(e) for e in self.evidence))

    def to_dict(self) -> Dict:
        return {"agent": self.agent, "kind": self.kind.value, "confidence": self.confidence, "reason": self.reason,
                "alternative_value": self.alternative_value, "evidence": list(self.evidence)}

    @classmethod
    def from_dict(cls, d: Mapping) -> "Claim":
        expected = {"agent", "kind", "confidence", "reason", "alternative_value", "evidence"}
        if set(d) != expected:
            raise ValueError(f"Claim keys must be exactly {sorted(expected)}, got {sorted(d)}")
        return cls(agent=d["agent"], kind=ClaimKind(d["kind"]), confidence=d["confidence"], reason=d["reason"],
                   alternative_value=d["alternative_value"], evidence=tuple(d["evidence"]))


@dataclass(frozen=True)
class ChallengeInput:
    """The frozen state every agent sees: the same object for all of them, and immutable."""
    run_id: str
    question: str
    answer: Answer
    facts: Tuple = ()          # the Facts D used (reasoning_engine.facts.Fact, themselves immutable)


@dataclass(frozen=True)
class ChallengeOutcome:
    result: Result                       # Answer unchanged, or Refused(CHALLENGED)
    claims: Tuple[Claim, ...]            # merged, in agent-name order
    log_version: str                     # content hash of the recorded claims
    replayed: bool                       # True when the claims came from the log, not from the agents


class ClaimStore(Protocol):
    def get(self, run_id: str) -> Optional[Tuple[str, Tuple[Claim, ...]]]: ...
    def put(self, run_id: str, version: str, claims: Tuple[Claim, ...]) -> None: ...


def claims_version(claims: Tuple[Claim, ...]) -> str:
    """Content hash of a merged claim list: the same claims in the same order always give the same version."""
    blob = json.dumps([c.to_dict() for c in claims], sort_keys=True, separators=(",", ":"))
    return hashlib.sha256(blob.encode("utf-8")).hexdigest()


class InMemoryClaimLog:
    """Append-only: a run's claims are written once. Re-recording the same claims is a no-op; different claims for
    a recorded run are refused (that would make a replay disagree with the original)."""

    def __init__(self) -> None:
        self._runs: Dict[str, Tuple[str, Tuple[Claim, ...]]] = {}
        self._lock = threading.Lock()

    def get(self, run_id: str) -> Optional[Tuple[str, Tuple[Claim, ...]]]:
        with self._lock:
            return self._runs.get(run_id)

    def put(self, run_id: str, version: str, claims: Tuple[Claim, ...]) -> None:
        with self._lock:
            existing = self._runs.get(run_id)
            if existing is not None:
                if existing[0] != version:
                    raise ClaimLogError(f"run {run_id} already has recorded claims (version {existing[0][:12]})")
                return
            self._runs[run_id] = (version, tuple(claims))


class JsonlClaimLog(InMemoryClaimLog):
    """The same append-only log, persisted as one JSON line per run so a replay survives a restart."""

    def __init__(self, path: Path) -> None:
        super().__init__()
        self._path = Path(path)
        if self._path.exists():
            for line in self._path.read_text(encoding="utf-8").splitlines():
                if line.strip():
                    rec = json.loads(line)
                    claims = tuple(Claim.from_dict(c) for c in rec["claims"])
                    if claims_version(claims) != rec["version"]:
                        raise ClaimLogError(f"claim log entry for run {rec['run_id']} does not match its version")
                    self._runs[rec["run_id"]] = (rec["version"], claims)

    def put(self, run_id: str, version: str, claims: Tuple[Claim, ...]) -> None:
        with self._lock:
            existing = self._runs.get(run_id)
            if existing is not None:
                if existing[0] != version:
                    raise ClaimLogError(f"run {run_id} already has recorded claims (version {existing[0][:12]})")
                return
            line = json.dumps({"run_id": run_id, "version": version, "claims": [c.to_dict() for c in claims]},
                              sort_keys=True, separators=(",", ":"))
            with self._path.open("a", encoding="utf-8") as f:
                f.write(line + "\n")
            self._runs[run_id] = (version, tuple(claims))


Agent = Callable[[ChallengeInput], Optional[Claim]]


def _ask(name: str, agent: Agent, inp: ChallengeInput) -> Optional[Claim]:
    try:
        claim = agent(inp)
    except Exception as e:  # an agent failure is data, not a crash
        return Claim(agent=name, kind=ClaimKind.ERROR, confidence=0.0, reason=f"{type(e).__name__}: {e}")
    if claim is None:
        return None
    if not isinstance(claim, Claim):
        return Claim(agent=name, kind=ClaimKind.ERROR, confidence=0.0,
                     reason=f"agent returned {type(claim).__name__}, not a Claim")
    if claim.agent != name:   # an agent speaks only for itself; the registry name is authoritative
        claim = Claim(agent=name, kind=claim.kind, confidence=claim.confidence, reason=claim.reason,
                      alternative_value=claim.alternative_value, evidence=claim.evidence)
    return claim


def adjudicate(answer: Answer, claims: Tuple[Claim, ...], threshold: float = DEFAULT_REFUSE_THRESHOLD) -> Result:
    """Agents never change the number. A dispute at or above `threshold` refuses; anything else returns `answer`."""
    disputes = [c for c in claims if c.kind is ClaimKind.DISPUTE and c.confidence >= threshold]
    if not disputes:
        return answer
    names = ", ".join(c.agent for c in disputes)
    return Refused(
        reason=(f"The computed {answer.goal or 'value'} was disputed by {names}; "
                "Senti will not give a figure its own specialist checks disagree with."),
        code=RefusalCode.CHALLENGED,
        details=tuple(f"{c.agent}: {c.reason}" for c in disputes),
    )


def challenge(
    result: Result,
    *,
    run_id: str,
    question: str,
    agents: Mapping[str, Agent],
    log: ClaimStore,
    facts: Tuple = (),
    threshold: float = DEFAULT_REFUSE_THRESHOLD,
    timeout_secs: float = DEFAULT_TIMEOUT_SECS,
) -> ChallengeOutcome:
    """Run A over D's result. See the module docstring for the contract."""
    if not isinstance(result, Answer):
        return ChallengeOutcome(result=result, claims=(), log_version="", replayed=False)
    if not 0.0 <= threshold <= 1.0:
        raise ValueError("threshold must be in [0, 1]")

    recorded = log.get(run_id)
    if recorded is not None:
        version, claims = recorded
        return ChallengeOutcome(result=adjudicate(result, claims, threshold), claims=claims,
                                log_version=version, replayed=True)

    inp = ChallengeInput(run_id=run_id, question=question, answer=result, facts=tuple(facts))
    names = sorted(agents)
    collected: Dict[str, Optional[Claim]] = {}
    if names:
        # Not a `with` block: its exit waits for every thread, so one hung agent would hold the answer hostage.
        pool = ThreadPoolExecutor(max_workers=len(names), thread_name_prefix="agent-challenge")
        try:
            futures = {n: pool.submit(_ask, n, agents[n], inp) for n in names}
            deadline = time.monotonic() + timeout_secs   # one deadline for the whole fan-out, not per agent
            for n in names:   # read in name order; completion order never matters
                try:
                    collected[n] = futures[n].result(timeout=max(0.0, deadline - time.monotonic()))
                except Exception as e:   # timeout: recorded like any other failure
                    collected[n] = Claim(agent=n, kind=ClaimKind.ERROR, confidence=0.0,
                                         reason=f"no answer within {timeout_secs:g}s ({type(e).__name__})")
        finally:
            pool.shutdown(wait=False, cancel_futures=True)
    return _record_and_adjudicate(result, names, collected, run_id, log, threshold)


def _record_and_adjudicate(result: Answer, names, collected: Mapping[str, Optional[Claim]], run_id: str,
                           log: ClaimStore, threshold: float) -> ChallengeOutcome:
    claims: Tuple[Claim, ...] = tuple(c for n in names if (c := collected.get(n)) is not None)
    version = claims_version(claims)
    log.put(run_id, version, claims)     # recorded BEFORE anything downstream reads them
    return ChallengeOutcome(result=adjudicate(result, claims, threshold), claims=claims,
                            log_version=version, replayed=False)


AsyncAgent = Callable[[ChallengeInput], Awaitable[Optional[Claim]]]


async def _ask_async(name: str, agent: AsyncAgent, inp: ChallengeInput) -> Optional[Claim]:
    try:
        claim = await agent(inp)
    except asyncio.CancelledError:
        raise
    except Exception as e:  # an agent failure is data, not a crash
        return Claim(agent=name, kind=ClaimKind.ERROR, confidence=0.0, reason=f"{type(e).__name__}: {e}")
    return _ask(name, lambda _inp: claim, inp)   # same None / not-a-Claim / renaming rules as the sync path


async def achallenge(
    result: Result,
    *,
    run_id: str,
    question: str,
    agents: Mapping[str, AsyncAgent],
    log: ClaimStore,
    facts: Tuple = (),
    threshold: float = DEFAULT_REFUSE_THRESHOLD,
    timeout_secs: float = DEFAULT_TIMEOUT_SECS,
) -> ChallengeOutcome:
    """`challenge` for agents that are coroutines (an async model backend). Same contract: one deadline for the
    whole fan-out, merge in agent-name order, log before adjudicating, replay from the log."""
    if not isinstance(result, Answer):
        return ChallengeOutcome(result=result, claims=(), log_version="", replayed=False)
    if not 0.0 <= threshold <= 1.0:
        raise ValueError("threshold must be in [0, 1]")

    recorded = log.get(run_id)
    if recorded is not None:
        version, claims = recorded
        return ChallengeOutcome(result=adjudicate(result, claims, threshold), claims=claims,
                                log_version=version, replayed=True)

    inp = ChallengeInput(run_id=run_id, question=question, answer=result, facts=tuple(facts))
    names = sorted(agents)
    collected: Dict[str, Optional[Claim]] = {}
    if names:
        tasks = {n: asyncio.ensure_future(_ask_async(n, agents[n], inp)) for n in names}
        await asyncio.wait(tasks.values(), timeout=timeout_secs)
        for n in names:   # read in name order; completion order never matters
            t = tasks[n]
            if t.done() and not t.cancelled():
                collected[n] = t.result()      # _ask_async never raises except on cancellation
            else:
                t.cancel()
                collected[n] = Claim(agent=n, kind=ClaimKind.ERROR, confidence=0.0,
                                     reason=f"no answer within {timeout_secs:g}s (TimeoutError)")
    return _record_and_adjudicate(result, names, collected, run_id, log, threshold)
