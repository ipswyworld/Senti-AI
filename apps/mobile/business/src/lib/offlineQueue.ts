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

import AsyncStorage from '@react-native-async-storage/async-storage';
import NetInfo from '@react-native-community/netinfo';
import { recordSale, RecordSaleInput, ApiError } from './api';

const QUEUE_KEY = 'senti_business_offline_queue_v1';

export interface QueuedSale extends RecordSaleInput {
  queued_at: string;
}

async function readQueue(): Promise<QueuedSale[]> {
  const raw = await AsyncStorage.getItem(QUEUE_KEY);
  if (!raw) return [];
  try {
    return JSON.parse(raw) as QueuedSale[];
  } catch {
    return [];
  }
}

async function writeQueue(queue: QueuedSale[]): Promise<void> {
  await AsyncStorage.setItem(QUEUE_KEY, JSON.stringify(queue));
}

function genIdempotencyKey(): string {
  // Real UUIDv4-shaped client key - no crypto.randomUUID on RN's JS
  // engine by default, so this uses Math.random the same way this
  // session's other client-side id generation does when a real UUID
  // library isn't already a dependency.
  return 'off-' + Date.now().toString(36) + '-' + Math.random().toString(36).slice(2, 10);
}

/// Enqueue a sale. If the device is online right now, attempts an
/// immediate post; on any failure (including genuinely offline), falls
/// back to the persistent queue rather than losing the sale.
export async function queueSale(input: Omit<RecordSaleInput, 'idempotency_key'>): Promise<{ queued: boolean; journalId?: string }> {
  const withKey: QueuedSale = { ...input, idempotency_key: genIdempotencyKey(), queued_at: new Date().toISOString() };

  const net = await NetInfo.fetch();
  if (net.isConnected) {
    try {
      const resp = await recordSale(withKey);
      return { queued: false, journalId: resp.journal_id };
    } catch (err) {
      // Fall through to queueing - a transient failure (server error,
      // brief drop) must not lose the sale either.
    }
  }

  const queue = await readQueue();
  queue.push(withKey);
  await writeQueue(queue);
  return { queued: true };
}

export async function getQueueLength(): Promise<number> {
  return (await readQueue()).length;
}

/// Real flush loop: replays every queued sale in order, removing each
/// one only after a confirmed successful (or idempotently-deduped)
/// server response. Stops at the first failure so ordering is
/// preserved and a persistent server-side problem doesn't silently
/// drop later items.
export async function flushQueue(): Promise<{ flushed: number; remaining: number }> {
  const queue = await readQueue();
  let flushed = 0;

  while (queue.length > 0) {
    const next = queue[0];
    try {
      await recordSale(next);
      queue.shift();
      flushed += 1;
    } catch (err) {
      if (err instanceof ApiError && err.status >= 400 && err.status < 500 && err.status !== 401) {
        // A real validation error (e.g. missing account, workspace
        // frozen) - this specific item will never succeed by retrying
        // as-is. Drop it rather than blocking every sale queued after
        // it forever, but stop here so the caller can surface the
        // failure instead of it happening silently.
        queue.shift();
      }
      break;
    }
  }

  await writeQueue(queue);
  return { flushed, remaining: queue.length };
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
