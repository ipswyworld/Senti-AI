// apps/mobile/personal/src/lib/writeQueue.ts
//
// Offline write queue (audit A-20). Pure TypeScript: storage, fetch,
// token lookup, clock, sleep and RNG are all injected, so it is unit-
// testable without a device and has no React Native imports.
//
// Contract (see docs/mobile/offline_strategy.md):
//   * enqueue() persists a pending POST/PUT/PATCH/DELETE with a stable
//     idempotency key BEFORE any network attempt, so a crash or a
//     dropped connection between "user tapped" and "server replied"
//     can never lose the write or double-apply it.
//   * The key is sent twice on replay: as the `Idempotency-Key` header
//     (core/api/src/idempotency.rs, used by MoMo/loan endpoints) and,
//     if the body is an object, as `idempotency_key` in the body
//     (ledger sale / adjust-stock read it from the body). The server
//     dedupes; a replay after a lost response never double-posts.
//   * flush() replays strictly in order. Head-of-line blocking is
//     deliberate: a later write may depend on an earlier one.
//       2xx            -> removed
//       401            -> STOP, keep everything, reason 'auth_required'
//       409 / 408 / 425 / 429 / 5xx / network
//                      -> STOP, retry later with exponential backoff
//                         (429 honours Retry-After). 409 is retryable
//                         because core/api returns it while a prior
//                         attempt with the same key is still in flight;
//                         after maxAttempts it is dead-lettered so a
//                         genuine business conflict is surfaced rather
//                         than retried forever.
//       other 4xx      -> dead-lettered (moved to `failed`), queue moves
//                         on; the user can see/discard it.

export interface KeyValueStorage {
  getItem(key: string): Promise<string | null>;
  setItem(key: string, value: string): Promise<void>;
  removeItem(key: string): Promise<void>;
}

export type FetchLike = (
  url: string,
  init: { method: string; headers: Record<string, string>; body?: string },
) => Promise<{
  status: number;
  ok: boolean;
  headers?: { get(name: string): string | null };
  json(): Promise<any>;
}>;

export type WriteMethod = 'POST' | 'PUT' | 'PATCH' | 'DELETE';

export interface PendingWrite {
  id: string;
  idempotencyKey: string;
  method: WriteMethod;
  path: string;
  body?: unknown;
  createdAt: number;
  attempts: number;
  nextAttemptAt: number;
  lastError?: string;
  lastStatus?: number;
}

export interface FailedWrite extends PendingWrite {
  failedAt: number;
  reason: string;
}

export type BlockedReason = 'backoff' | 'auth_required' | 'rate_limited' | 'network' | 'server_error' | 'conflict';

export interface FlushResult {
  flushed: number;
  remaining: number;
  deadLettered: number;
  blocked: BlockedReason | null;
}

export interface WriteQueueOptions {
  storage: KeyValueStorage;
  fetchImpl: FetchLike;
  baseUrl: string;
  getToken: () => Promise<string | null>;
  storageKey?: string;
  extraHeaders?: Record<string, string>;
  now?: () => number;
  random?: () => number;
  baseDelayMs?: number;
  maxDelayMs?: number;
  maxAttempts?: number;
  onDeadLetter?: (item: FailedWrite) => void;
}

interface Persisted {
  v: 1;
  pending: PendingWrite[];
  failed: FailedWrite[];
}

const DEFAULT_KEY = 'senti_write_queue_v1';

export function backoffDelayMs(attempts: number, baseMs: number, maxMs: number, random: () => number): number {
  const exp = Math.min(maxMs, baseMs * 2 ** Math.max(0, attempts - 1));
  // Full jitter on the upper half: [exp/2, exp]. Avoids every queued
  // device retrying in lockstep after an outage.
  return Math.round(exp / 2 + (exp / 2) * random());
}

export function newIdempotencyKey(now: () => number = Date.now, random: () => number = Math.random): string {
  const rand = () => Math.floor(random() * 0xffffffff).toString(16).padStart(8, '0');
  return `mob-${now().toString(36)}-${rand()}${rand()}`;
}

export function createWriteQueue(opts: WriteQueueOptions) {
  const {
    storage,
    fetchImpl,
    baseUrl,
    getToken,
    storageKey = DEFAULT_KEY,
    extraHeaders = {},
    now = Date.now,
    random = Math.random,
    baseDelayMs = 1000,
    maxDelayMs = 5 * 60 * 1000,
    maxAttempts = 8,
    onDeadLetter,
  } = opts;

  // All read-modify-write cycles on the persisted blob run through this
  // chain so a concurrent enqueue() can never be overwritten by a flush
  // holding a stale snapshot (the lost-write race found in
  // apps/mobile/business/src/lib/offlineQueue.ts).
  let chain: Promise<unknown> = Promise.resolve();
  function locked<T>(fn: () => Promise<T>): Promise<T> {
    const run = chain.then(fn, fn);
    chain = run.catch(() => undefined);
    return run;
  }

  async function load(): Promise<Persisted> {
    const raw = await storage.getItem(storageKey);
    if (!raw) return { v: 1, pending: [], failed: [] };
    try {
      const parsed = JSON.parse(raw);
      return {
        v: 1,
        pending: Array.isArray(parsed?.pending) ? parsed.pending : [],
        failed: Array.isArray(parsed?.failed) ? parsed.failed : [],
      };
    } catch {
      // Corrupt blob: keep it aside for diagnosis instead of destroying it.
      await storage.setItem(`${storageKey}.corrupt.${now()}`, raw);
      return { v: 1, pending: [], failed: [] };
    }
  }

  async function save(state: Persisted): Promise<void> {
    await storage.setItem(storageKey, JSON.stringify(state));
  }

  async function enqueue(
    method: WriteMethod,
    path: string,
    body?: unknown,
    opt: { idempotencyKey?: string } = {},
  ): Promise<PendingWrite> {
    return locked(async () => {
      const state = await load();
      const item: PendingWrite = {
        id: `w-${now().toString(36)}-${state.pending.length}-${Math.floor(random() * 1e6).toString(36)}`,
        idempotencyKey: opt.idempotencyKey || newIdempotencyKey(now, random),
        method,
        path,
        body,
        createdAt: now(),
        attempts: 0,
        nextAttemptAt: 0,
      };
      state.pending.push(item);
      await save(state);
      return item;
    });
  }

  async function snapshot(): Promise<{ pending: PendingWrite[]; failed: FailedWrite[] }> {
    const s = await locked(load);
    return { pending: s.pending, failed: s.failed };
  }

  async function discardFailed(id: string): Promise<void> {
    await locked(async () => {
      const s = await load();
      s.failed = s.failed.filter((f) => f.id !== id);
      await save(s);
    });
  }

  async function retryFailed(id: string): Promise<void> {
    await locked(async () => {
      const s = await load();
      const f = s.failed.find((x) => x.id === id);
      if (!f) return;
      s.failed = s.failed.filter((x) => x.id !== id);
      const { failedAt, reason, ...rest } = f;
      s.pending.push({ ...rest, attempts: 0, nextAttemptAt: 0, lastError: undefined, lastStatus: undefined });
      await save(s);
    });
  }

  // Sign-out: queued bodies hold amounts and descriptions, so nothing may stay on the device.
  async function clear(): Promise<void> {
    await locked(() => storage.removeItem(storageKey));
  }

  function buildBody(item: PendingWrite): string | undefined {
    if (item.body === undefined) return undefined;
    if (item.body && typeof item.body === 'object' && !Array.isArray(item.body)) {
      return JSON.stringify({ idempotency_key: item.idempotencyKey, ...(item.body as object) });
    }
    return JSON.stringify(item.body);
  }

  let flushing: Promise<FlushResult> | null = null;

  async function flushOnce(force: boolean): Promise<FlushResult> {
    let flushed = 0;
    let deadLettered = 0;

    for (;;) {
      const head = await locked(async () => (await load()).pending[0] ?? null);
      if (!head) return { flushed, remaining: 0, deadLettered, blocked: null };

      if (!force && head.nextAttemptAt > now()) {
        const remaining = (await snapshot()).pending.length;
        return { flushed, remaining, deadLettered, blocked: 'backoff' };
      }

      const token = await getToken();
      const headers: Record<string, string> = {
        'Content-Type': 'application/json',
        'Idempotency-Key': head.idempotencyKey,
        ...extraHeaders,
      };
      if (token) headers.Authorization = `Bearer ${token}`;

      let status = 0;
      let retryAfterMs: number | null = null;
      let errText = '';
      try {
        const resp = await fetchImpl(`${baseUrl}${head.path}`, {
          method: head.method,
          headers,
          body: buildBody(head),
        });
        status = resp.status;
        if (resp.status === 429) {
          const ra = Number(resp.headers?.get('Retry-After'));
          if (Number.isFinite(ra) && ra >= 0) retryAfterMs = ra * 1000;
        }
        if (!resp.ok) {
          const b = await resp.json().catch(() => null);
          errText = String(b?.error?.message || b?.error || b?.message || `http_${resp.status}`);
        }
      } catch (e: any) {
        status = 0;
        errText = String(e?.message || 'network_error');
      }

      if (status >= 200 && status < 300) {
        await locked(async () => {
          const s = await load();
          s.pending = s.pending.filter((p) => p.id !== head.id);
          await save(s);
        });
        flushed += 1;
        continue;
      }

      if (status === 401) {
        const remaining = (await snapshot()).pending.length;
        return { flushed, remaining, deadLettered, blocked: 'auth_required' };
      }

      const retryable =
        status === 0 || status === 408 || status === 409 || status === 425 || status === 429 || status >= 500;

      const outcome = await locked(async () => {
        const s = await load();
        const idx = s.pending.findIndex((p) => p.id === head.id);
        if (idx < 0) return { dead: false, remaining: s.pending.length };
        const cur = s.pending[idx];
        cur.attempts += 1;
        cur.lastError = errText;
        cur.lastStatus = status;
        if (!retryable || cur.attempts >= maxAttempts) {
          s.pending.splice(idx, 1);
          const failed: FailedWrite = {
            ...cur,
            failedAt: now(),
            reason: !retryable ? `rejected_${status}` : `gave_up_after_${cur.attempts}_attempts_${status}`,
          };
          s.failed.push(failed);
          await save(s);
          try { onDeadLetter?.(failed); } catch { /* listener must not break the queue */ }
          return { dead: true, remaining: s.pending.length };
        }
        cur.nextAttemptAt = now() + (retryAfterMs ?? backoffDelayMs(cur.attempts, baseDelayMs, maxDelayMs, random));
        await save(s);
        return { dead: false, remaining: s.pending.length };
      });

      if (outcome.dead) {
        deadLettered += 1;
        if (retryable) {
          // Gave up on a retryable error: the head is gone, but the
          // condition (outage/conflict) likely still holds - stop here
          // rather than burning through later writes.
          return { flushed, remaining: outcome.remaining, deadLettered, blocked: blockedFor(status) };
        }
        continue; // a definite client error: later writes are independent
      }
      return { flushed, remaining: outcome.remaining, deadLettered, blocked: blockedFor(status) };
    }
  }

  function blockedFor(status: number): BlockedReason {
    if (status === 0) return 'network';
    if (status === 429) return 'rate_limited';
    if (status === 409) return 'conflict';
    return 'server_error';
  }

  // Single-flight: overlapping triggers (NetInfo fires often) share one run.
  function flush(opt: { force?: boolean } = {}): Promise<FlushResult> {
    if (!flushing) {
      flushing = flushOnce(!!opt.force).finally(() => { flushing = null; });
    }
    return flushing;
  }

  return { enqueue, flush, snapshot, discardFailed, retryFailed, clear };
}

export type WriteQueue = ReturnType<typeof createWriteQueue>;
