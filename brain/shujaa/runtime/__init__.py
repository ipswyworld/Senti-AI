"""
runtime/ - per the brain/shujaa/ architecture: "The execution environment
responsible for managing cognitive execution, scheduling, lifecycle
management, concurrency, orchestration, state transitions, and
coordination between all cognitive modules."

The layer above cognitive_core/: that module IS one cognitive loop
(perception -> memory -> reasoning -> narration -> validation ->
reflection); this module manages RUNNING (potentially many concurrent)
invocations of it - or of anything else async, it's not hardcoded to
cognitive_core.think() specifically, though that's the primary intended
caller. A session registry with start/status/cancel/wait, and timeout
enforcement wrapping whatever coroutine was started.
"""
import asyncio
import time
import uuid
from dataclasses import dataclass, field
from enum import Enum
from typing import Any, Awaitable, Callable, Optional


class SessionStatus(str, Enum):
    RUNNING   = "running"
    COMPLETED = "completed"
    FAILED    = "failed"
    CANCELLED = "cancelled"
    TIMED_OUT = "timed_out"


class RuntimeError_(Exception):
    """Named with a trailing underscore to avoid shadowing the Python
    builtin RuntimeError - this module is explicitly ABOUT runtime
    management, so the name collision risk is real and worth avoiding
    deliberately rather than accidentally."""
    pass


@dataclass
class Session:
    session_id:  str
    status:      SessionStatus
    started_at:  float = field(default_factory=time.time)
    finished_at: Optional[float] = None
    result:      Any = None
    error:       Optional[str] = None


class Runtime:
    """Not a singleton/module-global by design - a caller managing
    multiple independent sets of sessions (e.g. per-tenant isolation)
    creates separate Runtime instances rather than sharing one global
    registry, unlike checkpoints/'s module-level default-store convenience
    (which is a reasonable single global for that narrower use case)."""

    def __init__(self):
        self._sessions: dict[str, Session] = {}
        self._tasks:    dict[str, asyncio.Task] = {}

    def start(
        self,
        coro: Awaitable[Any],
        timeout_secs: Optional[float] = None,
        session_id: Optional[str] = None,
    ) -> str:
        sid = session_id or str(uuid.uuid4())
        if sid in self._sessions and self._sessions[sid].status == SessionStatus.RUNNING:
            raise RuntimeError_(f"session '{sid}' is already running")

        self._sessions[sid] = Session(session_id=sid, status=SessionStatus.RUNNING)
        task = asyncio.ensure_future(self._run(sid, coro, timeout_secs))
        self._tasks[sid] = task
        return sid

    async def _run(self, sid: str, coro: Awaitable[Any], timeout_secs: Optional[float]) -> None:
        session = self._sessions[sid]
        try:
            if timeout_secs is not None:
                result = await asyncio.wait_for(coro, timeout=timeout_secs)
            else:
                result = await coro
            session.status = SessionStatus.COMPLETED
            session.result = result
        except asyncio.TimeoutError:
            session.status = SessionStatus.TIMED_OUT
            session.error = f"timed out after {timeout_secs}s"
        except asyncio.CancelledError:
            session.status = SessionStatus.CANCELLED
            session.error = "cancelled"
        except Exception as e:
            session.status = SessionStatus.FAILED
            session.error = str(e)
        finally:
            session.finished_at = time.time()

    def status(self, session_id: str) -> Session:
        if session_id not in self._sessions:
            raise RuntimeError_(f"no session '{session_id}'")
        return self._sessions[session_id]

    def cancel(self, session_id: str) -> None:
        task = self._tasks.get(session_id)
        if task is not None and not task.done():
            task.cancel()

    async def wait(self, session_id: str) -> Any:
        """Blocks until the session finishes, then returns its result -
        raises RuntimeError_ if the session ended in FAILED/CANCELLED/
        TIMED_OUT rather than returning None silently, so a caller can't
        mistake "the session failed" for "the session returned nothing"."""
        task = self._tasks.get(session_id)
        if task is None:
            raise RuntimeError_(f"no session '{session_id}'")
        await asyncio.gather(task, return_exceptions=True)
        session = self._sessions[session_id]
        if session.status != SessionStatus.COMPLETED:
            raise RuntimeError_(f"session '{session_id}' ended as {session.status.value}: {session.error}")
        return session.result

    def active_sessions(self) -> list[str]:
        return [sid for sid, s in self._sessions.items() if s.status == SessionStatus.RUNNING]
