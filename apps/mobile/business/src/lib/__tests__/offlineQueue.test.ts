import AsyncStorage from '@react-native-async-storage/async-storage';
import NetInfo from '@react-native-community/netinfo';
import {
  flushQueue,
  getFailedSales,
  getQueueLength,
  isRetryableStatus,
  queueSale,
  watchAndFlush,
} from '../offlineQueue';
import { storage } from '../savedReads';
import { setToken } from '../api';
import { installFakeApi } from '../../../jest/fakeApi';

const SALE_PATH = 'POST /api/v2/workspace/ledger/sale';
const sale = (amount: number) => ({ amount, payment_method: 'cash' as const });

function online(v: boolean) {
  (NetInfo.fetch as jest.Mock).mockResolvedValue({ isConnected: v });
}

beforeEach(async () => {
  await AsyncStorage.clear();
  online(true);
});

describe('isRetryableStatus', () => {
  it('retries transient statuses (incl. 409 in-flight and 401) and not definite rejections', () => {
    for (const s of [0, 401, 408, 409, 425, 429, 500, 503]) expect(isRetryableStatus(s)).toBe(true);
    for (const s of [400, 403, 404, 422]) expect(isRetryableStatus(s)).toBe(false);
  });
});

describe('queueSale', () => {
  it('posts immediately when online and never queues on success', async () => {
    const api = installFakeApi({ [SALE_PATH]: { body: { journal_id: 'J1' } } });
    const out = await queueSale(sale(100));
    expect(out).toEqual({ queued: false, journalId: 'J1' });
    expect(await getQueueLength()).toBe(0);
    expect(api.calls[0].body.idempotency_key).toMatch(/^off-/);
  });

  it('queues (does not lose) a sale when offline, without any request', async () => {
    online(false);
    const api = installFakeApi({});
    expect(await queueSale(sale(100))).toEqual({ queued: true });
    expect(api.calls).toHaveLength(0);
    expect(await getQueueLength()).toBe(1);
  });

  it('queues on a transient server error and on a dropped connection', async () => {
    installFakeApi({ [SALE_PATH]: 503 });
    expect((await queueSale(sale(1))).queued).toBe(true);
    installFakeApi({ [SALE_PATH]: () => { throw new TypeError('offline'); } });
    expect((await queueSale(sale(2))).queued).toBe(true);
    expect(await getQueueLength()).toBe(2);
  });

  it('rethrows a definite rejection instead of queueing something that can never post', async () => {
    installFakeApi({ [SALE_PATH]: { status: 422, body: { error: { message: 'account missing' } } } });
    await expect(queueSale(sale(1))).rejects.toMatchObject({ status: 422, message: 'account missing' });
    expect(await getQueueLength()).toBe(0);
  });
});

describe('flushQueue', () => {
  async function seed(...amounts: number[]) {
    online(false);
    for (const a of amounts) await queueSale(sale(a));
    online(true);
  }

  it('replays in order with the ORIGINAL idempotency keys and empties the queue', async () => {
    await seed(1, 2, 3);
    const stored = JSON.parse((await storage.getItem('senti_business_offline_queue_v1'))!);
    const api = installFakeApi({ [SALE_PATH]: { body: { journal_id: 'j' } } });
    expect(await flushQueue()).toEqual({ flushed: 3, remaining: 0 });
    expect(api.calls.map((c) => c.body.amount)).toEqual([1, 2, 3]);
    expect(api.calls.map((c) => c.body.idempotency_key)).toEqual(stored.map((s: any) => s.idempotency_key));
  });

  it("never posts one person's sale with another person's session", async () => {
    const jwt = (sub: string) => `h.${Buffer.from(JSON.stringify({ sub })).toString('base64url')}.s`;
    await setToken(jwt('alice'));
    await seed(5);
    await setToken(jwt('bob'));
    const api = installFakeApi({ [SALE_PATH]: { body: {} } });
    expect(await flushQueue()).toEqual({ flushed: 0, remaining: 0 });
    expect(api.calls).toHaveLength(0);
    await setToken(jwt('alice'));
    expect(await flushQueue()).toEqual({ flushed: 1, remaining: 0 });
    expect(api.calls[0].body).not.toHaveProperty('account');
  });

  it('stops at the first transient failure, keeping it and everything after', async () => {
    await seed(1, 2, 3);
    let n = 0;
    const api = installFakeApi({ [SALE_PATH]: () => (++n === 2 ? { status: 503 } : { body: {} }) });
    expect(await flushQueue()).toEqual({ flushed: 1, remaining: 2 });
    expect(api.calls).toHaveLength(2);
  });

  it('409 (prior attempt still in flight) is kept for retry, NOT dropped (regression)', async () => {
    await seed(7);
    installFakeApi({ [SALE_PATH]: { status: 409, body: { error: { code: 'CONFLICT', message: 'in progress' } } } });
    expect(await flushQueue()).toEqual({ flushed: 0, remaining: 1 });
    expect(await getFailedSales()).toEqual([]);
    // and it posts on a later flush
    installFakeApi({ [SALE_PATH]: { body: {} } });
    expect(await flushQueue()).toEqual({ flushed: 1, remaining: 0 });
  });

  it('429 and 401 are kept for retry', async () => {
    await seed(1);
    installFakeApi({ [SALE_PATH]: 429 });
    expect((await flushQueue()).remaining).toBe(1);
    installFakeApi({ [SALE_PATH]: 401 });
    expect((await flushQueue()).remaining).toBe(1);
  });

  it('a definite 4xx goes to the failed list (visible) and later sales still flush', async () => {
    await seed(1, 2);
    let n = 0;
    installFakeApi({
      [SALE_PATH]: () => (++n === 1 ? { status: 422, body: { error: { message: 'bad account' } } } : { body: {} }),
    });
    expect(await flushQueue()).toEqual({ flushed: 1, remaining: 0 });
    const failed = await getFailedSales();
    expect(failed).toHaveLength(1);
    expect(failed[0]).toMatchObject({ amount: 1, status: 422, reason: 'bad account' });
  });

  it('a sale queued WHILE a flush is in flight is not lost (regression: stale-snapshot overwrite)', async () => {
    await seed(1);
    let release!: () => void;
    const gate = new Promise<void>((r) => { release = r; });
    let n = 0;
    installFakeApi({
      [SALE_PATH]: async () => {
        if (++n === 1) await gate;
        return { body: {} };
      },
    });
    const flushing = flushQueue();
    await new Promise((r) => setTimeout(r, 0));

    online(false);
    await queueSale(sale(2)); // enqueued mid-flush
    release();
    await flushing;
    // sale 2 must still be there (flush may also have picked it up; it must not be LOST)
    const remaining = await getQueueLength();
    const posted = n;
    expect(remaining + (posted - 1)).toBeGreaterThanOrEqual(1); // sale 2 either posted or still queued
    expect(remaining === 1 || posted === 2).toBe(true);
  });

  it('overlapping flushes share one run (no double posting)', async () => {
    await seed(1);
    const api = installFakeApi({ [SALE_PATH]: { body: {} } });
    const [a, b] = await Promise.all([flushQueue(), flushQueue()]);
    expect(a).toEqual(b);
    expect(api.calls).toHaveLength(1);
  });

  it('a corrupt stored queue reads as empty rather than crashing', async () => {
    await AsyncStorage.setItem('senti_business_offline_queue_v1', '{oops');
    expect(await getQueueLength()).toBe(0);
    expect(await flushQueue()).toEqual({ flushed: 0, remaining: 0 });
  });
});

describe('watchAndFlush', () => {
  it('flushes when connectivity returns and reports how many posted', async () => {
    online(false);
    await queueSale(sale(5));
    installFakeApi({ [SALE_PATH]: { body: {} } });
    let listener: ((s: any) => void) | undefined;
    (NetInfo.addEventListener as jest.Mock).mockImplementation((cb) => { listener = cb; return () => undefined; });
    const onFlush = jest.fn();
    watchAndFlush(onFlush);
    listener!({ isConnected: true });
    await new Promise((r) => setTimeout(r, 20));
    expect(onFlush).toHaveBeenCalledWith({ flushed: 1, remaining: 0 });
  });
});
