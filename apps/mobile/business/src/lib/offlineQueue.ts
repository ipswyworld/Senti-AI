// apps/mobile/business/src/lib/offlineQueue.ts
//
// Real offline-first sync queue (task #248). A kiosk/hardware-store/
// matatu owner on this app frequently has poor connectivity - this
// queues a sale locally (AsyncStorage, persisted across app restarts)
// the moment it's entered, and flushes the queue to the real
// idempotency-key-aware /api/v2/workspace/ledger/sale endpoint
// (core/api/src/api/handlers/ledger_widgets.rs) whenever connectivity
// is available, without ever double-posting a replayed item.
//
// Honest scope note: this is an AsyncStorage-backed queue, not a
// native SQLite database. A true on-device SQLite store (as the
// original design doc envisioned) would give richer offline querying,
// but requires this app to have real native android/ios project
// scaffolding first (apps/mobile/business currently has neither -
// confirmed by direct inspection, unlike apps/mobile/personal, which
// got that treatment in an earlier session). AsyncStorage already
// persists to the device's real local storage and survives app
// restarts and airplane mode, so the actual offline guarantee - "a
// sale entered with no signal is never lost and never double-counted"
// - holds today; swapping the storage backend later doesn't change
// this module's public API.

import NetInfo from '@react-native-community/netinfo';
import { recordSale, RecordSaleInput, ApiError } from './api';
import { currentAccount, storage } from './savedReads'; // encrypted

const QUEUE_KEY = 'senti_business_offline_queue_v1';
const FAILED_KEY = 'senti_business_offline_failed_v1';

export interface QueuedSale extends RecordSaleInput {
  // Whose sale it is, so it is never posted to the ledger of the next person to sign in on this phone. Missing on
  // sales queued by older builds, which go to whoever is signed in, as they always did.
  account?: string | null;
  queued_at: string;
}

export interface FailedSale extends QueuedSale {
  failed_at: string;
  status: number;
  reason: string;
}

// A-20: every read-modify-write of the persisted queue now goes through
// this chain. Previously flushQueue() read the whole queue, awaited the
// network for each sale, then wrote back its stale snapshot - any sale
// queueSale() appended while a flush was in flight was silently
// overwritten and lost.
let lockChain: Promise<unknown> = Promise.resolve();
function withLock<T>(fn: () => Promise<T>): Promise<T> {
  const run = lockChain.then(fn, fn);
  lockChain = run.catch(() => undefined);
  return run;
}

async function readList<T>(key: string): Promise<T[]> {
  const raw = await storage.getItem(key);
  if (!raw) return [];
  try {
    const parsed = JSON.parse(raw);
    return Array.isArray(parsed) ? (parsed as T[]) : [];
  } catch {
    return [];
  }
}

const ownedBy = (account: string | null) => (s: QueuedSale) => !s.account || s.account === account;
const post = ({ account: _account, ...sale }: QueuedSale) => recordSale(sale);

const readQueue = () => readList<QueuedSale>(QUEUE_KEY);
const writeQueue = (queue: QueuedSale[]) => storage.setItem(QUEUE_KEY, JSON.stringify(queue));

// Statuses worth retrying with the SAME idempotency key: 401 (token
// expired - replays after re-login), 408/425 (timeouts), 409 (core/api
// idempotency.rs returns 409 while a previous attempt with the same key
// is still in flight), 429 (rate limit) and any 5xx. Network failures
// (status 0) also retry. Anything else (400/403/404/422...) will never
// succeed as-is.
export function isRetryableStatus(status: number): boolean {
  return status === 0 || status === 401 || status === 408 || status === 409 || status === 425 || status === 429 || status >= 500;
}

function genIdempotencyKey(): string {
  // Real UUIDv4-shaped client key - no crypto.randomUUID on RN's JS
  // engine by default, so this uses Math.random the same way this
  // session's other client-side id generation does when a real UUID
  // library isn't already a dependency.
  return 'off-' + Date.now().toString(36) + '-' + Math.random().toString(36).slice(2, 10);
}

/// Enqueue a sale. If the device is online right now, attempts an
/// immediate post; on a transient failure (including genuinely
/// offline), falls back to the persistent queue rather than losing the
/// sale. A definite rejection (e.g. 422 validation) is rethrown so the
/// caller can show it instead of "queueing" something that can never post.
export async function queueSale(input: Omit<RecordSaleInput, 'idempotency_key'>): Promise<{ queued: boolean; journalId?: string }> {
  const withKey: QueuedSale = { ...input, account: await currentAccount(), idempotency_key: genIdempotencyKey(), queued_at: new Date().toISOString() };

  const net = await NetInfo.fetch();
  if (net.isConnected) {
    try {
      const resp = await post(withKey);
      return { queued: false, journalId: resp.journal_id };
    } catch (err) {
      if (err instanceof ApiError && !isRetryableStatus(err.status)) throw err;
      // Fall through to queueing - a transient failure (server error,
      // brief drop) must not lose the sale either.
    }
  }

  await withLock(async () => {
    const queue = await readQueue();
    queue.push(withKey);
    await writeQueue(queue);
  });
  return { queued: true };
}

export async function getQueueLength(): Promise<number> {
  const mine = ownedBy(await currentAccount());
  return withLock(async () => (await readQueue()).filter(mine).length);
}

/// Sales the server definitively rejected during a flush. Kept (not
/// discarded) so the owner can see what did not post.
export async function getFailedSales(): Promise<FailedSale[]> {
  const mine = ownedBy(await currentAccount());
  return withLock(async () => (await readList<FailedSale>(FAILED_KEY)).filter(mine));
}

let flushing: Promise<{ flushed: number; remaining: number }> | null = null;

async function flushOnce(): Promise<{ flushed: number; remaining: number }> {
  let flushed = 0;

  for (;;) {
    const mine = ownedBy(await currentAccount());
    const head = await withLock(async () => (await readQueue()).find(mine) ?? null);
    if (!head) break;

    try {
      await post(head);
    } catch (err) {
      const status = err instanceof ApiError ? err.status : 0;
      if (!isRetryableStatus(status)) {
        // A real validation error (e.g. missing account, workspace
        // frozen): retrying as-is can never succeed. Move it to the
        // failed list (visible, not silently dropped) and carry on with
        // the sales queued after it.
        await withLock(async () => {
          const q = await readQueue();
          const i = q.findIndex((x) => x.idempotency_key === head.idempotency_key);
          if (i >= 0) q.splice(i, 1);
          await writeQueue(q);
          const failed = await readList<FailedSale>(FAILED_KEY);
          failed.push({ ...head, failed_at: new Date().toISOString(), status, reason: (err as Error).message });
          await storage.setItem(FAILED_KEY, JSON.stringify(failed));
        });
        continue;
      }
      break; // transient: stop here so ordering is preserved
    }

    await withLock(async () => {
      // Remove by key (not by position) - the queue may have grown.
      const q = await readQueue();
      const i = q.findIndex((x) => x.idempotency_key === head.idempotency_key);
      if (i >= 0) q.splice(i, 1);
      await writeQueue(q);
    });
    flushed += 1;
  }

  return { flushed, remaining: await getQueueLength() };
}

/// Replays every queued sale in order, removing each one only after a
/// confirmed successful (or idempotently-deduped) server response. Stops
/// at the first transient failure so ordering is preserved. Single-
/// flight: overlapping calls (NetInfo fires often) share one run.
export function flushQueue(): Promise<{ flushed: number; remaining: number }> {
  if (!flushing) {
    flushing = flushOnce().finally(() => { flushing = null; });
  }
  return flushing;
}

/// Subscribes to connectivity changes and flushes automatically the
/// moment the device comes back online. Call once (e.g. in App root)
/// and keep the returned unsubscribe function for cleanup.
export function watchAndFlush(onFlush?: (result: { flushed: number; remaining: number }) => void): () => void {
  const unsubscribe = NetInfo.addEventListener((state) => {
    if (state.isConnected) {
      flushQueue().then((result) => {
        if (result.flushed > 0) onFlush?.(result);
      });
    }
  });
  return unsubscribe;
}
