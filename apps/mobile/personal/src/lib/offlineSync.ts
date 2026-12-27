// apps/mobile/personal/src/lib/offlineSync.ts
//
// The offline side of the app (docs/mobile/offline_strategy.md): expenses typed without a connection wait in the
// write queue and are sent later, and a few reads keep their last answer.
//
// Everything is encrypted on the phone (encryptedStorage.ts) and stored per account. The account is the `sub` of the session token, so when one person's session ends
// and another signs in on the same phone, neither sees the other's data and queued writes never reach the wrong
// ledger. clearOfflineData() removes an account's data at sign-out.
import NetInfo from '@react-native-community/netinfo';
import { AppState } from 'react-native';
import { create } from 'zustand';
import { API_BASE_URL, ApiError, getToken } from './api';
import { createEncryptedStorage } from './encryptedStorage';
import { createWriteQueue, FailedWrite, PendingWrite, WriteQueue } from './writeQueue';

const CACHE_PREFIX = 'senti_cache_v1';
const storage = createEncryptedStorage('senti.personal.storage');
const RETRY_EVERY_MS = 30_000;

/** The account a session token belongs to. Read for storage keys only; the server is what verifies the token. */
export function accountOf(token: string | null): string | null {
  if (!token) return null;
  try {
    const part = token.split('.')[1].replace(/-/g, '+').replace(/_/g, '/');
    const claims = JSON.parse((globalThis as any).atob(part.padEnd(Math.ceil(part.length / 4) * 4, '=')));
    return typeof claims.sub === 'string' && claims.sub ? claims.sub : 'unknown';
  } catch {
    return 'unknown';
  }
}

const queues = new Map<string, WriteQueue>();

function queueFor(account: string): WriteQueue {
  let queue = queues.get(account);
  if (!queue) {
    queue = createWriteQueue({
      storage,
      storageKey: `senti_write_queue_v1:${account}`,
      baseUrl: API_BASE_URL,
      fetchImpl: (url, init) => fetch(url, init),
      extraHeaders: { 'X-Platform': 'mobile-personal' },
      // Another account may have signed in since: send nothing with their token. The server then answers 401 and the
      // queue keeps everything for the owner's next sign-in.
      getToken: async () => {
        const token = await getToken();
        return accountOf(token) === account ? token : null;
      },
    });
    queues.set(account, queue);
  }
  return queue;
}

async function currentQueue(): Promise<WriteQueue | null> {
  const account = accountOf(await getToken());
  return account ? queueFor(account) : null;
}

export type SubmitResult = 'saved' | 'queued';

interface SyncState {
  pending: PendingWrite[];
  failed: FailedWrite[];
  // Changes each time queued writes reach the server, so a screen can reload.
  syncedAt: number;
  refresh: () => Promise<void>;
  submit: (method: 'POST' | 'PUT' | 'PATCH' | 'DELETE', path: string, body: Record<string, unknown>) => Promise<SubmitResult>;
  flush: (force?: boolean) => Promise<void>;
  retry: (id: string) => Promise<void>;
  discard: (id: string) => Promise<void>;
}

export const useOfflineSync = create<SyncState>((set, get) => ({
  pending: [],
  failed: [],
  syncedAt: 0,

  refresh: async () => {
    const queue = await currentQueue();
    set(queue ? await queue.snapshot() : { pending: [], failed: [] });
  },

  // Stores the write first, then tries to send it. 'queued' means it is safe on this phone but not on the server yet.
  // Throws when the server refuses it, so the form can show why and keep what was typed.
  submit: async (method, path, body) => {
    const queue = await currentQueue();
    if (!queue) throw new ApiError('session_expired', 401, 'UNAUTHORIZED');
    const item = await queue.enqueue(method, path, body);
    await get().flush(true);
    // A flush that was already finishing when we joined it may have missed this write.
    if (get().pending.some((p) => p.id === item.id && p.attempts === 0)) await get().flush(true);

    const refused = get().failed.find((f) => f.id === item.id);
    if (refused) {
      await get().discard(item.id);
      throw new ApiError(refused.lastError || 'request_failed', refused.lastStatus || 0);
    }
    return get().pending.some((p) => p.id === item.id) ? 'queued' : 'saved';
  },

  flush: async (force = false) => {
    const queue = await currentQueue();
    if (!queue) return;
    const result = await queue.flush({ force });
    await get().refresh();
    if (result.flushed > 0) set((s) => ({ syncedAt: s.syncedAt + 1 }));
  },

  retry: async (id) => {
    await (await currentQueue())?.retryFailed(id);
    await get().flush(true);
  },

  discard: async (id) => {
    await (await currentQueue())?.discardFailed(id);
    await get().refresh();
  },
}));

/** Sends queued writes when the connection returns, when the app comes to the front, and every 30 s while any wait. */
export function watchSync(): () => void {
  const flush = () => { useOfflineSync.getState().flush().catch(() => undefined); };
  const net = NetInfo.addEventListener((state) => { if (state.isConnected) flush(); });
  const app = AppState.addEventListener('change', (state) => { if (state === 'active') flush(); });
  const timer = setInterval(() => { if (useOfflineSync.getState().pending.length > 0) flush(); }, RETRY_EVERY_MS);
  return () => {
    net();
    app.remove();
    clearInterval(timer);
  };
}

export interface CachedRead<T> {
  data: T;
  /** Null when `data` is fresh; otherwise when it was saved. */
  savedAt: number | null;
}

/** Fetches, keeping the answer. With no connection or a failing server it returns the last answer if young enough. */
export async function cachedGet<T>(
  name: string,
  maxAgeMs: number,
  fetcher: () => Promise<T>,
  // What to keep, when that is less than what is shown.
  keep: (data: T) => T = (data) => data,
): Promise<CachedRead<T>> {
  const account = accountOf(await getToken());
  const key = `${CACHE_PREFIX}:${account}:${name}`;
  try {
    const data = await fetcher();
    if (account) await storage.setItem(key, JSON.stringify({ savedAt: Date.now(), data: keep(data) })).catch(() => undefined);
    return { data, savedAt: null };
  } catch (e) {
    const unreachable = e instanceof ApiError && (e.status === 0 || e.status >= 500);
    const raw = account && unreachable ? await storage.getItem(key).catch(() => null) : null;
    if (raw) {
      try {
        const saved = JSON.parse(raw);
        if (Date.now() - saved.savedAt <= maxAgeMs) return { data: saved.data as T, savedAt: saved.savedAt };
      } catch { /* an unreadable entry is the same as none */ }
    }
    throw e;
  }
}

/** Removes everything stored for the account of `token`. */
export async function clearOfflineData(token: string | null): Promise<void> {
  const account = accountOf(token);
  if (account) {
    await queueFor(account).clear();
    const keys = await storage.getAllKeys();
    await Promise.all(keys.filter((k) => k.startsWith(`${CACHE_PREFIX}:${account}:`)).map((k) => storage.removeItem(k)));
  }
  useOfflineSync.setState({ pending: [], failed: [] });
}
