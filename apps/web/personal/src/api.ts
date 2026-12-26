// apps/web/personal/src/api.ts
//
// Real API client for Senti Personal. Every method here calls a real,
// verified core/api route (read directly from core/api/src/api/routes.rs
// and the matching handler file before being added - no guessed shapes).
//
// Error handling contract: sentiFetch throws ApiError on any failure
// (network, 4xx, 5xx). Callers must handle it - there is no silent
// mock-data fallback here. A failed request is a failed request.

import type { PublicKeyCredentialCreationOptionsJSON, RegistrationResponseJSON } from '@simplewebauthn/browser';
import { isAbort } from './lib/errors';
import type {
  AuthResponse, ChatMessage, ChatSearchHit, CurrencyConversion, Me, Memory, MemoryFields, NewTransaction,
  NotificationGroup, NotificationPref, OcrResult, Passkey, QueryResponse, SendMessageResponse, Session,
  SignupProofFields, Thread, ThreadDetail, Transaction, TransactionSummary,
} from './types';

const API_URL: string = import.meta.env.VITE_API_URL || 'http://localhost:8000';

class ApiError extends Error {
  status: number;
  retryAfter: number | null;

  constructor(message: string, status: number, { retryAfter }: { retryAfter?: number } = {}) {
    super(message);
    this.name = 'ApiError';
    this.status = status;
    // Seconds the server asked us to wait (429/503 Retry-After), when it sent one.
    this.retryAfter = retryAfter ?? null;
  }
}

// Status-specific wording for responses whose body carries no message of
// its own (rate limiters and gateways commonly answer with an empty body),
// so the user never sees a bare "Request failed" for these.
const STATUS_FALLBACKS: Record<number, string> = {
  403: "You don't have permission to do that.",
  409: 'That conflicts with the current state - refresh and try again.',
  429: 'Too many requests - please wait a moment and try again.',
};

// Turns a non-2xx response into an ApiError. `error` may be a string or an
// { message } object depending on which handler produced it.
const toApiError = async (resp: Response, fallback = 'Request failed') => {
  const body = await resp.json().catch(() => ({}));
  const raw = body?.error ?? body?.message;
  const fromBody = typeof raw === 'string' ? raw : raw?.message;
  const retryAfter = Number(resp.headers?.get?.('Retry-After'));
  return new ApiError(
    fromBody || STATUS_FALLBACKS[resp.status] || fallback,
    resp.status,
    { retryAfter: Number.isFinite(retryAfter) && retryAfter > 0 ? retryAfter : undefined },
  );
};

const PUBLIC_PATHS = ['/api/v2/auth/login', '/api/v2/auth/register'];

interface Cancellable { signal?: AbortSignal }

// T is what the route returns; a 204 resolves to null, so routes that answer 204 are typed as null.
const sentiFetch = async <T = unknown>(path: string, options: RequestInit = {}): Promise<T> => {
  const token = localStorage.getItem('senti_token') || '';

  let resp: Response;
  try {
    resp = await fetch(`${API_URL}${path}`, {
      ...options,
      headers: {
        'Content-Type': 'application/json',
        ...(token ? { Authorization: `Bearer ${token}` } : {}),
        ...(options.headers || {}),
      },
    });
  } catch (err) {
    // A user-initiated abort (stop button) is not a real error - let it
    // propagate as-is so callers can distinguish "stopped" from "failed".
    if (isAbort(err)) throw err;
    throw new ApiError('Network error - check your connection', 0);
  }

  if (resp.status === 401) {
    localStorage.removeItem('senti_token');
    if (!PUBLIC_PATHS.includes(path)) {
      window.location.href = '/login';
    }
    throw new ApiError('Session expired, please sign in again', 401);
  }

  if (!resp.ok) throw await toApiError(resp);

  if (resp.status === 204) return null as T;
  // A 2xx with a non-JSON body (proxy error page, truncated response) is a
  // failed request, not a raw SyntaxError leaking to the UI.
  try {
    return await resp.json();
  } catch {
    throw new ApiError('Unexpected response from the server', resp.status);
  }
};

// ── STRUCTURED CONTENT BLOCKS (Track A) ─────────────────────
// FormBlock.submit_action_ref (ui/web/types.ts) is a real API path the
// backend attaches to a generated form block; this is the one generic
// pass-through so BlockRenderer.tsx doesn't need a bespoke method per
// possible action. Deliberately thin - no guessed payload shaping,
// callers pass exactly the field values the form collected.
export const submitBlockAction = (actionRef: string, fields: Record<string, unknown>) =>
  sentiFetch(actionRef, { method: 'POST', body: JSON.stringify(fields) });

// ── AUTH ─────────────────────────────────────────────────────
// core/api/src/api/routes.rs: /api/v2/auth/{register,login,me,logout}
// proof: { website, turnstile_token } from components/SignupProof.
export const authRegister = (phone: string, name: string, proof: SignupProofFields = {}) =>
  sentiFetch<AuthResponse>('/api/v2/auth/register', { method: 'POST', body: JSON.stringify({ phone, name, ...proof }) });

export const authLogin = (phone: string) =>
  sentiFetch<AuthResponse>('/api/v2/auth/login', { method: 'POST', body: JSON.stringify({ phone }) });

// Real response shape (core/api/src/api/handlers/auth.rs MeResponse):
// { user_hash_prefix, tier, mode, tenant_id, expires_in_secs,
//   name_display, member_since }
export const authMe = () => sentiFetch<Me>('/api/v2/auth/me');

export const authLogout = () =>
  sentiFetch('/api/v2/auth/logout', { method: 'POST' }).catch(() => null);

// ── CHAT THREADS ─────────────────────────────────────────────
// core/api/src/api/handlers/chat.rs
export const listThreads = () => sentiFetch<Thread[]>('/api/v2/chat/thread');

export const createThread = (title?: string | null) =>
  sentiFetch<Thread>('/api/v2/chat/thread', { method: 'POST', body: JSON.stringify({ title: title ?? null }) });

export const getThread = (threadId: string) => sentiFetch<ThreadDetail>(`/api/v2/chat/thread/${threadId}`);

export const archiveThread = (threadId: string) =>
  sentiFetch(`/api/v2/chat/thread/${threadId}`, { method: 'DELETE' });

// New endpoint (rename_thread, added alongside this rebuild) - real
// AI-generated titles get persisted here after the first exchange.
export const renameThread = (threadId: string, title: string) =>
  sentiFetch(`/api/v2/chat/thread/${threadId}`, { method: 'PATCH', body: JSON.stringify({ title }) });

// A reply carries its text in `response` and has no role, so it can't be rendered as a message until it is converted.
export const replyToMessage = (reply: SendMessageResponse): ChatMessage => ({
  message_id: reply.message_id,
  role: 'assistant',
  content: reply.response,
  fee_used: reply.fee_used,
  response_type: reply.response_type,
  latency_ms: reply.latency_ms,
  blocks: reply.blocks,
});

export const sendMessage = (threadId: string, content: string, { signal }: Cancellable = {}) =>
  sentiFetch<SendMessageResponse>('/api/v2/chat/message', {
    method: 'POST',
    body: JSON.stringify({ thread_id: threadId, content }),
    signal,
  });

// ── PERSONAL QUERY (calculators + one-shot AI asks) ─────────
// core/api/src/api/handlers/query.rs: QueryRequest { query, thread_id }
export const processPersonalQuery = (query: string, threadId?: string | null, { signal }: Cancellable = {}) =>
  sentiFetch<QueryResponse>('/api/v2/personal/process', {
    method: 'POST',
    body: JSON.stringify({ query, thread_id: threadId ?? null }),
    signal,
  });

// ── OCR / DOCUMENT UPLOAD ────────────────────────────────────
// Real route (core/api/src/api/routes.rs:605): /api/v2/business/ocr/process
// (the only OCR route that exists today - the earlier prototype pointed
// at a nonexistent /api/v2/ocr/upload; fixed here).
export const uploadDocument = async (file: File, tenantId: string, documentType = 'receipt'): Promise<OcrResult> => {
  const token = localStorage.getItem('senti_token') || '';
  const form = new FormData();
  form.append('file', file);
  form.append('tenant_id', tenantId);
  form.append('document_type', documentType);

  let resp: Response;
  try {
    resp = await fetch(`${API_URL}/api/v2/business/ocr/process`, {
      method: 'POST',
      headers: token ? { Authorization: `Bearer ${token}` } : {},
      body: form,
    });
  } catch {
    throw new ApiError('Network error - check your connection', 0);
  }

  // Same session handling as sentiFetch: an expired token on upload must
  // not leave the user stuck with a dead session and a generic failure.
  if (resp.status === 401) {
    localStorage.removeItem('senti_token');
    window.location.href = '/login';
    throw new ApiError('Session expired, please sign in again', 401);
  }
  if (!resp.ok) throw await toApiError(resp, 'Upload failed');
  return resp.json();
};

// ── CURRENCY ──────────────────────────────────────────────────
// core/api/src/api/proxy.rs proxies straight through to the real
// currency service; request shape confirmed via sdk/typescript's
// currency.convert (amount, from_ccy, to_ccy) / rates(base).
export const convertCurrency = (amount: number, fromCcy: string, toCcy: string) =>
  sentiFetch<CurrencyConversion>('/api/v2/currency/convert', {
    method: 'POST',
    body: JSON.stringify({ amount, from_ccy: fromCcy, to_ccy: toCcy }),
  });

export const getCurrencyRates = (base = 'KES') =>
  sentiFetch(`/api/v2/currency/rates?base=${encodeURIComponent(base)}`);

// ── SETTINGS: MEMORY / PERSONALIZATION ───────────────────────
// core/api/src/me.rs - real user_memory.core_facts, wraps
// senti_core's MemoryStore trait (already used internally by the chat
// pipeline, never exposed to the user before this).
export const getMemory = () => sentiFetch<Memory>('/api/v2/me/memory');

export const updateMemory = (fields: MemoryFields) =>
  sentiFetch('/api/v2/me/memory', { method: 'PATCH', body: JSON.stringify(fields) });

export const clearMemory = () =>
  sentiFetch('/api/v2/me/memory', { method: 'DELETE' });

// ── SETTINGS: SECURITY / SESSIONS ────────────────────────────
// core/api/src/me.rs - real user_sessions table, scoped to caller only.
export const listMySessions = () => sentiFetch<Session[]>('/api/v2/me/sessions');

export const revokeMySession = (sessionId: string) =>
  sentiFetch(`/api/v2/me/sessions/${sessionId}`, { method: 'DELETE' });

// ── SETTINGS: NOTIFICATIONS ───────────────────────────────────
// core/api/src/me.rs - real notification_prefs table.
export const getNotificationPrefs = () => sentiFetch<NotificationPref[]>('/api/v2/me/notification-prefs');

export const setNotificationPref = (channelType: string, eventType: string, enabled: boolean) =>
  sentiFetch('/api/v2/me/notification-prefs', {
    method: 'PUT',
    body: JSON.stringify({ channel_type: channelType, event_type: eventType, enabled }),
  });

// ── NOTIFICATION CENTER (real inbox) ─────────────────────────
// core/api/src/notification_center.rs - real notification_log table,
// already dispatched into by real backend events; this was previously
// only ever read by admin tooling, never a personal-tier inbox UI.
export const listNotifications = () => sentiFetch<NotificationGroup[]>('/api/v2/notification-center');

export const unreadNotificationCount = () => sentiFetch<{ unread: number }>('/api/v2/notification-center/unread-count');

export const markNotificationRead = (id: string) =>
  sentiFetch(`/api/v2/notification-center/${id}/read`, { method: 'POST' });

export const markAllNotificationsRead = () =>
  sentiFetch('/api/v2/notification-center/read-all', { method: 'POST' });

// ── CHAT: search / edit / regenerate ─────────────────────────
// core/api/src/me.rs::search_chat + core/api/src/api/handlers/chat.rs's
// edit_message/regenerate_last_message - real ILIKE search over the
// caller's own threads/messages, and a real edit-and-resubmit /
// regenerate flow (deliberately separate from universal_search.rs,
// which is Control-Centre-only scope and never touches personal chats).
export const searchChat = (q: string) =>
  sentiFetch<ChatSearchHit[]>(`/api/v2/chat/search?q=${encodeURIComponent(q)}`);

export const regenerateLastMessage = (threadId: string, { signal }: Cancellable = {}) =>
  sentiFetch<SendMessageResponse>(`/api/v2/chat/thread/${threadId}/regenerate`, { method: 'POST', signal });

export const editMessage = (messageId: string, content: string, { signal }: Cancellable = {}) =>
  sentiFetch<SendMessageResponse>(`/api/v2/chat/message/${messageId}`, {
    method: 'PATCH',
    body: JSON.stringify({ content }),
    signal,
  });

// ── SETTINGS: PERSONAL TRANSACTIONS (real v1 ledger) ─────────
// core/api/src/me.rs - real personal_transactions table. Manual entry +
// a real destination for OCR-scanned receipts; deliberately not a bank/
// M-Pesa statement importer, which stays a named, separate project.
export const listTransactions = () => sentiFetch<Transaction[]>('/api/v2/me/transactions');

export const createTransaction = (fields: NewTransaction) =>
  sentiFetch<Transaction>('/api/v2/me/transactions', { method: 'POST', body: JSON.stringify(fields) });

export const getTransactionSummary = () => sentiFetch<TransactionSummary>('/api/v2/me/transactions/summary');

// ── SETTINGS: DATA EXPORT ─────────────────────────────────────
export const exportMyData = () => sentiFetch('/api/v2/me/export');

// ── SETTINGS: PASSKEY ENROLLMENT ──────────────────────────────
// core/api/src/api/handlers/auth.rs - real WebAuthn (webauthn_rs),
// already wired for personal-tier login; this adds the browser-side
// navigator.credentials integration that never existed.
export const passkeyRegisterStart = (phone: string, name: string) =>
  sentiFetch<{ publicKey: PublicKeyCredentialCreationOptionsJSON }>('/api/v2/auth/passkey/register/start', { method: 'POST', body: JSON.stringify({ phone, name }) });

export const passkeyRegisterComplete = (phone: string, regData: RegistrationResponseJSON) =>
  sentiFetch<AuthResponse>('/api/v2/auth/passkey/register/complete', { method: 'POST', body: JSON.stringify({ phone, reg_data: regData }) });

export const listMyPasskeys = () => sentiFetch<Passkey[]>('/api/v2/me/passkeys');

export const deleteMyPasskey = (createdAtIso: string) =>
  sentiFetch(`/api/v2/me/passkeys/${encodeURIComponent(createdAtIso)}`, { method: 'DELETE' });

export { sentiFetch, API_URL, ApiError };
