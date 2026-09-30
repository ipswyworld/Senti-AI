import {
  backoffDelayMs,
  createWriteQueue,
  FetchLike,
  KeyValueStorage,
  newIdempotencyKey,
} from '../writeQueue';

function memoryStorage(): KeyValueStorage & { data: Map<string, string> } {
  const data = new Map<string, string>();
  return {
    data,
    getItem: async (k) => (data.has(k) ? data.get(k)! : null),
    setItem: async (k, v) => { data.set(k, v); },
    removeItem: async (k) => { data.delete(k); },
  };
}

function resp(status: number, body: any = {}, headers: Record<string, string> = {}) {
  return {
    status,
    ok: status >= 200 && status < 300,
    headers: { get: (k: string) => headers[k] ?? null },
    json: async () => body,
  };
}

function setup(over: Partial<Parameters<typeof createWriteQueue>[0]> = {}) {
  const storage = memoryStorage();
  const fetchImpl = jest.fn() as jest.MockedFunction<FetchLike>;
  let t = 1_000_000;
  const clock = { now: () => t, advance: (ms: number) => { t += ms; } };
  const q = createWriteQueue({
    storage,
    fetchImpl,
    baseUrl: 'http://api.test',
    getToken: async () => 'tok',
    now: clock.now,
    random: (() => { let r = 0.1; return () => (r = (r + 0.137) % 1); })(),
    ...over,
  });
  return { q, storage, fetchImpl, clock };
}

describe('backoffDelayMs / newIdempotencyKey', () => {
  it('grows exponentially, is capped, and stays within [exp/2, exp]', () => {
    expect(backoffDelayMs(1, 1000, 60000, () => 0)).toBe(500);
    expect(backoffDelayMs(1, 1000, 60000, () => 1)).toBe(1000);
    expect(backoffDelayMs(3, 1000, 60000, () => 1)).toBe(4000);
    expect(backoffDelayMs(20, 1000, 60000, () => 1)).toBe(60000);
  });

  it('generates unique, prefixed keys', () => {
    const a = newIdempotencyKey();
    const b = newIdempotencyKey();
    expect(a).toMatch(/^mob-/);
    expect(a).not.toBe(b);
  });
});

describe('enqueue', () => {
  it('persists before any network call and assigns a stable key', async () => {
    const { q, storage, fetchImpl } = setup();
    const item = await q.enqueue('POST', '/api/v2/pay', { amount: 5 });
    expect(fetchImpl).not.toHaveBeenCalled();
    expect(item.idempotencyKey).toBeTruthy();
    const persisted = JSON.parse(storage.data.get('senti_write_queue_v1')!);
    expect(persisted.pending).toHaveLength(1);
    expect(persisted.pending[0].idempotencyKey).toBe(item.idempotencyKey);
  });

  it('survives an app restart: a new queue over the same storage sees the writes', async () => {
    const { q, storage } = setup();
    await q.enqueue('POST', '/a', { n: 1 });
    await q.enqueue('POST', '/b', { n: 2 });
    const q2 = createWriteQueue({
      storage, fetchImpl: jest.fn(), baseUrl: 'x', getToken: async () => null,
    });
    const snap = await q2.snapshot();
    expect(snap.pending.map((p) => p.path)).toEqual(['/a', '/b']);
  });

  it('does not lose writes enqueued concurrently', async () => {
    const { q } = setup();
    await Promise.all(Array.from({ length: 25 }, (_, i) => q.enqueue('POST', `/p/${i}`, { i })));
    const snap = await q.snapshot();
    expect(snap.pending).toHaveLength(25);
    expect(new Set(snap.pending.map((p) => p.idempotencyKey)).size).toBe(25);
  });

  it('an enqueue issued while a flush is in flight is kept (lost-write race)', async () => {
    const { q, fetchImpl } = setup();
    await q.enqueue('POST', '/first', { n: 1 });
    let release!: () => void;
    fetchImpl.mockImplementationOnce(
      () => new Promise((r) => { release = () => r(resp(200)); }) as any,
    );
    const flushing = q.flush();
    await new Promise((r) => setImmediate(r));
    await q.enqueue('POST', '/second', { n: 2 });
    release();
    await flushing;
    const snap = await q.snapshot();
    expect(snap.pending.map((p) => p.path)).toEqual(['/second']);
  });
});

describe('flush: success path', () => {
  it('replays in order, with auth + Idempotency-Key header and idempotency_key in the body', async () => {
    const { q, fetchImpl } = setup();
    const a = await q.enqueue('POST', '/api/v2/workspace/ledger/sale', { amount: 100 });
    const b = await q.enqueue('POST', '/api/v2/workspace/ledger/sale', { amount: 200 });
    fetchImpl.mockResolvedValue(resp(200) as any);

    const out = await q.flush();
    expect(out).toEqual({ flushed: 2, remaining: 0, deadLettered: 0, blocked: null });

    const [u1, i1] = fetchImpl.mock.calls[0];
    const [, i2] = fetchImpl.mock.calls[1];
    expect(u1).toBe('http://api.test/api/v2/workspace/ledger/sale');
    expect(i1.headers.Authorization).toBe('Bearer tok');
    expect(i1.headers['Idempotency-Key']).toBe(a.idempotencyKey);
    expect(JSON.parse(i1.body!)).toEqual({ idempotency_key: a.idempotencyKey, amount: 100 });
    expect(i2.headers['Idempotency-Key']).toBe(b.idempotencyKey);
  });

  it('never overrides an explicit idempotency_key already in the body', async () => {
    const { q, fetchImpl } = setup();
    await q.enqueue('POST', '/x', { idempotency_key: 'mine', v: 1 });
    fetchImpl.mockResolvedValue(resp(200) as any);
    await q.flush();
    expect(JSON.parse(fetchImpl.mock.calls[0][1].body!).idempotency_key).toBe('mine');
  });

  it('honours a caller-supplied idempotency key and omits Authorization when signed out', async () => {
    const { q, fetchImpl } = setup({ getToken: async () => null });
    await q.enqueue('POST', '/x', undefined, { idempotencyKey: 'given-1' });
    fetchImpl.mockResolvedValue(resp(204) as any);
    await q.flush();
    const init = fetchImpl.mock.calls[0][1];
    expect(init.headers['Idempotency-Key']).toBe('given-1');
    expect(init.headers.Authorization).toBeUndefined();
    expect(init.body).toBeUndefined();
  });

  it('an empty queue flushes to a clean no-op', async () => {
    const { q, fetchImpl } = setup();
    expect(await q.flush()).toEqual({ flushed: 0, remaining: 0, deadLettered: 0, blocked: null });
    expect(fetchImpl).not.toHaveBeenCalled();
  });
});

describe('flush: retryable failures', () => {
  it('network error stops at the head, keeps order, and backs off', async () => {
    const { q, fetchImpl, clock } = setup();
    await q.enqueue('POST', '/a', { n: 1 });
    await q.enqueue('POST', '/b', { n: 2 });
    fetchImpl.mockRejectedValueOnce(new TypeError('Network request failed'));
    const out = await q.flush();
    expect(out).toMatchObject({ flushed: 0, remaining: 2, blocked: 'network' });
    expect(fetchImpl).toHaveBeenCalledTimes(1); // /b was NOT attempted past the blocked head

    // still inside the backoff window -> no request
    expect((await q.flush()).blocked).toBe('backoff');
    expect(fetchImpl).toHaveBeenCalledTimes(1);

    // after the window, it retries the same head and drains
    clock.advance(10_000);
    fetchImpl.mockResolvedValue(resp(200) as any);
    const out2 = await q.flush();
    expect(out2).toMatchObject({ flushed: 2, remaining: 0, blocked: null });
    expect(fetchImpl.mock.calls.map((c) => c[0])).toEqual([
      'http://api.test/a', 'http://api.test/a', 'http://api.test/b',
    ]);
  });

  it('force ignores the backoff window', async () => {
    const { q, fetchImpl } = setup();
    await q.enqueue('POST', '/a', {});
    fetchImpl.mockResolvedValueOnce(resp(503) as any);
    await q.flush();
    fetchImpl.mockResolvedValue(resp(200) as any);
    expect((await q.flush({ force: true })).flushed).toBe(1);
  });

  it('409 (prior attempt still in flight) is retried with the SAME key, not dropped', async () => {
    const { q, fetchImpl, clock } = setup();
    const item = await q.enqueue('POST', '/api/v2/pay', { amount: 1 });
    fetchImpl.mockResolvedValueOnce(resp(409, { error: { code: 'CONFLICT', message: 'in progress' } }) as any);
    const out = await q.flush();
    expect(out).toMatchObject({ blocked: 'conflict', remaining: 1, deadLettered: 0 });
    clock.advance(60_000);
    fetchImpl.mockResolvedValueOnce(resp(200) as any);
    expect((await q.flush()).flushed).toBe(1);
    const keys = fetchImpl.mock.calls.map((c) => c[1].headers['Idempotency-Key']);
    expect(keys).toEqual([item.idempotencyKey, item.idempotencyKey]);
  });

  it('429 honours Retry-After over the computed backoff', async () => {
    const { q, fetchImpl, clock } = setup({ baseDelayMs: 10 });
    await q.enqueue('POST', '/a', {});
    fetchImpl.mockResolvedValueOnce(resp(429, {}, { 'Retry-After': '30' }) as any);
    expect((await q.flush()).blocked).toBe('rate_limited');
    clock.advance(29_000);
    expect((await q.flush()).blocked).toBe('backoff');
    clock.advance(2_000);
    fetchImpl.mockResolvedValueOnce(resp(200) as any);
    expect((await q.flush()).flushed).toBe(1);
  });

  it('5xx is retryable', async () => {
    const { q, fetchImpl } = setup();
    await q.enqueue('POST', '/a', {});
    fetchImpl.mockResolvedValueOnce(resp(502) as any);
    const out = await q.flush();
    expect(out).toMatchObject({ blocked: 'server_error', remaining: 1 });
    expect((await q.snapshot()).pending[0]).toMatchObject({ attempts: 1, lastStatus: 502 });
  });

  it('gives up after maxAttempts and dead-letters instead of retrying forever', async () => {
    const dead: any[] = [];
    const { q, fetchImpl, clock } = setup({ maxAttempts: 3, onDeadLetter: (f) => dead.push(f) });
    await q.enqueue('POST', '/a', {});
    fetchImpl.mockResolvedValue(resp(409, { error: { message: 'still conflicting' } }) as any);
    for (let i = 0; i < 3; i++) {
      await q.flush();
      clock.advance(10 * 60_000);
    }
    const snap = await q.snapshot();
    expect(snap.pending).toHaveLength(0);
    expect(snap.failed).toHaveLength(1);
    expect(snap.failed[0].reason).toMatch(/gave_up_after_3_attempts_409/);
    expect(dead).toHaveLength(1);
  });
});

describe('flush: non-retryable and auth', () => {
  it('401 stops everything and keeps every write (user must sign in again)', async () => {
    const { q, fetchImpl } = setup();
    await q.enqueue('POST', '/a', {});
    await q.enqueue('POST', '/b', {});
    fetchImpl.mockResolvedValueOnce(resp(401) as any);
    const out = await q.flush();
    expect(out).toMatchObject({ blocked: 'auth_required', remaining: 2, flushed: 0 });
    expect((await q.snapshot()).pending).toHaveLength(2);
  });

  it('a definite 4xx dead-letters that write and continues with the next', async () => {
    const dead: any[] = [];
    const { q, fetchImpl } = setup({ onDeadLetter: (f) => dead.push(f) });
    await q.enqueue('POST', '/bad', {});
    await q.enqueue('POST', '/good', {});
    fetchImpl
      .mockResolvedValueOnce(resp(422, { error: { code: 'VALIDATION_ERROR', message: 'nope' } }) as any)
      .mockResolvedValueOnce(resp(200) as any);
    const out = await q.flush();
    expect(out).toEqual({ flushed: 1, remaining: 0, deadLettered: 1, blocked: null });
    const snap = await q.snapshot();
    expect(snap.failed[0]).toMatchObject({ path: '/bad', reason: 'rejected_422', lastError: 'nope' });
    expect(dead[0].path).toBe('/bad');
  });

  it('a throwing onDeadLetter listener does not break the queue', async () => {
    const { q, fetchImpl } = setup({ onDeadLetter: () => { throw new Error('boom'); } });
    await q.enqueue('POST', '/bad', {});
    fetchImpl.mockResolvedValueOnce(resp(400) as any);
    await expect(q.flush()).resolves.toMatchObject({ deadLettered: 1 });
  });

  it('retryFailed re-queues a dead letter with a fresh attempt budget; discardFailed removes it', async () => {
    const { q, fetchImpl } = setup();
    const item = await q.enqueue('POST', '/bad', {});
    fetchImpl.mockResolvedValueOnce(resp(400) as any);
    await q.flush();
    await q.retryFailed(item.id);
    let snap = await q.snapshot();
    expect(snap.failed).toHaveLength(0);
    expect(snap.pending[0]).toMatchObject({ id: item.id, attempts: 0, idempotencyKey: item.idempotencyKey });

    fetchImpl.mockResolvedValueOnce(resp(400) as any);
    await q.flush();
    await q.discardFailed(item.id);
    snap = await q.snapshot();
    expect(snap.failed).toHaveLength(0);
    expect(snap.pending).toHaveLength(0);
  });
});

describe('flush: concurrency and corruption', () => {
  it('overlapping flush() calls share one run (no duplicate sends)', async () => {
    const { q, fetchImpl } = setup();
    await q.enqueue('POST', '/a', {});
    fetchImpl.mockResolvedValue(resp(200) as any);
    const [r1, r2] = await Promise.all([q.flush(), q.flush()]);
    expect(r1).toBe(r2);
    expect(fetchImpl).toHaveBeenCalledTimes(1);
  });

  it('a corrupt blob is set aside, not crashed on or silently destroyed', async () => {
    const { q, storage } = setup();
    storage.data.set('senti_write_queue_v1', '{not json');
    expect((await q.snapshot()).pending).toEqual([]);
    const aside = [...storage.data.keys()].filter((k) => k.includes('.corrupt.'));
    expect(aside).toHaveLength(1);
    expect(storage.data.get(aside[0])).toBe('{not json');
  });
});
