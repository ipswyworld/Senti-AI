// Keeps the last answer of a few reads, encrypted, so the app still shows something without a connection
// (docs/mobile/offline_strategy.md). Kept per account and removed at sign-out.
import { ApiError, getToken } from './api';
import { createEncryptedStorage } from './encryptedStorage';

export const storage = createEncryptedStorage('senti.business.storage');
export const DAY_MS = 24 * 60 * 60 * 1000;
const PREFIX = 'senti_business_saved_v1';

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

export const currentAccount = async () => accountOf(await getToken());

export interface SavedRead<T> {
  data: T;
  /** Null when `data` is fresh; otherwise when it was saved. */
  savedAt: number | null;
}

export const isUnreachable = (e: unknown) => e instanceof ApiError && (e.status === 0 || e.status >= 500);

/** Fetches, keeping the answer. With no connection or a failing server it returns the last answer if young enough. */
export async function savedGet<T>(name: string, maxAgeMs: number, fetcher: () => Promise<T>): Promise<SavedRead<T>> {
  const account = await currentAccount();
  const key = `${PREFIX}:${account}:${name}`;
  try {
    const data = await fetcher();
    if (account) await storage.setItem(key, JSON.stringify({ savedAt: Date.now(), data })).catch(() => undefined);
    return { data, savedAt: null };
  } catch (e) {
    const raw = account && isUnreachable(e) ? await storage.getItem(key).catch(() => null) : null;
    if (raw) {
      try {
        const saved = JSON.parse(raw);
        if (Date.now() - saved.savedAt <= maxAgeMs) return { data: saved.data as T, savedAt: saved.savedAt };
      } catch { /* an unreadable entry is the same as none */ }
    }
    throw e;
  }
}

/** Removes the saved reads of the account of `token`. Queued sales stay: they are money not yet recorded. */
export async function clearSavedReads(token: string | null): Promise<void> {
  const account = accountOf(token);
  if (!account) return;
  const keys = await storage.getAllKeys();
  await Promise.all(keys.filter((k) => k.startsWith(`${PREFIX}:${account}:`)).map((k) => storage.removeItem(k)));
}

export const savedLabel = (savedAt: number) =>
  `Showing figures saved ${new Date(savedAt).toLocaleString('en-KE', { dateStyle: 'medium', timeStyle: 'short' })}`;
