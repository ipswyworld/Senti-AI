// apps/mobile/personal/src/lib/api.ts
//
// Real API client, rewritten to match core/api's actual contracts
// exactly (confirmed by reading core/api/src/api/handlers/{auth,chat}.rs
// and the working reference client apps/web/personal/src/api.js before
// writing this - no guessed field names). Two real bugs fixed from the
// previous version of this file:
//   1. BASE_URL read process.env.EXPO_PUBLIC_API_URL, an Expo-only
//      convention that never populates in this bare React Native CLI
//      project (confirmed via babel.config.js - no Expo/env plugin).
//      Now reads react-native-config's Config.API_BASE_URL, populated
//      from .env at native build time (see .env.example).
//   2. authApi.login posted {email, password} to a route that requires
//      {phone} only (personal tier is phone-based, no password) - same
//      mismatch already found and fixed for senti_control_centre's
//      staff login earlier. chatApi used {message, session_id} against
//      a route expecting {content, thread_id}, and called a
//      /api/v2/chat/history endpoint that doesn't exist at all.

import Config from 'react-native-config';
import AsyncStorage from '@react-native-async-storage/async-storage';

const BASE_URL = Config.API_BASE_URL || 'http://10.0.2.2:8000';

const TOKEN_KEY = 'senti_access_token';

export async function getToken(): Promise<string | null> {
  return AsyncStorage.getItem(TOKEN_KEY);
}

export async function setToken(token: string): Promise<void> {
  return AsyncStorage.setItem(TOKEN_KEY, token);
}

export async function clearToken(): Promise<void> {
  return AsyncStorage.removeItem(TOKEN_KEY);
}

async function request<T>(
  method:  string,
  path:    string,
  body?:   any,
  params?: Record<string, string>,
): Promise<T> {
  const token = await getToken();

  let url = `${BASE_URL}${path}`;
  if (params) {
    const qs = new URLSearchParams(params).toString();
    url      = `${url}?${qs}`;
  }

  const headers: Record<string, string> = {
    'Content-Type': 'application/json',
    'X-Platform':   'mobile-personal',
  };
  if (token) headers['Authorization'] = `Bearer ${token}`;

  let resp: Response;
  try {
    resp = await fetch(url, {
      method,
      headers,
      body: body !== undefined ? JSON.stringify(body) : undefined,
    });
  } catch {
    throw new Error('network_error');
  }

  if (resp.status === 401) {
    await clearToken();
    throw new Error('session_expired');
  }

  if (!resp.ok) {
    const err = await resp.json().catch(() => ({ error: resp.statusText }));
    throw new Error(err.error || err.message || 'request_failed');
  }

  if (resp.status === 204) return undefined as T;
  return resp.json();
}

export const api = {
  get:    <T>(path: string, params?: Record<string, string>) =>
    request<T>('GET', path, undefined, params),
  post:   <T>(path: string, body?: any) => request<T>('POST', path, body),
  patch:  <T>(path: string, body?: any) => request<T>('PATCH', path, body),
  put:    <T>(path: string, body?: any) => request<T>('PUT', path, body),
  delete: <T>(path: string) => request<T>('DELETE', path),
};

// -- AUTH -----------------------------------------------------
// core/api/src/api/handlers/auth.rs: personal tier is phone-only, no
// password/email/OTP (beta mode) - PersonalLoginRequest{phone},
// PersonalRegisterRequest{phone, name?}, AuthResponse{token, user_hash,
// tier, expires_in}.
export const authApi = {
  register: (phone: string, name?: string) =>
    api.post<{ token: string; user_hash: string; tier: string; expires_in: number }>(
      '/api/v2/auth/register', { phone, name },
    ),
  login: (phone: string) =>
    api.post<{ token: string; user_hash: string; tier: string; expires_in: number }>(
      '/api/v2/auth/login', { phone },
    ),
  me: () => api.get<{
    user_hash_prefix: string; tier: string; mode: string; tenant_id: string | null;
    expires_in_secs: number; name_display: string | null; member_since: string;
  }>('/api/v2/auth/me'),
  logout: () => api.post('/api/v2/auth/logout'),
};

// -- CHAT (threads + messages) --------------------------------
// core/api/src/api/handlers/chat.rs: threads are listed/created/read
// separately from sending a message. SendMessageRequest{content,
// thread_id?}; SendMessageResponse now also carries an optional
// `blocks` array of structured UI blocks (see ui/mobile/types.ts) -
// passed through untouched here, real rendering is a mobile
// BlockRenderer follow-up (Track A2's web version already exists).
export interface ThreadSummary {
  thread_id: string;
  title: string | null;
  thread_type: string;
  status: string;
  message_count: number;
  last_active_at: string;
  created_at: string;
}

export interface MessageResponse {
  message_id: string;
  role: string;
  content: string;
  intent: string | null;
  fee_used: boolean;
  latency_ms: number | null;
  created_at: string;
  blocks?: unknown[] | null;
}

export interface SendMessageResponse {
  message_id: string;
  thread_id: string;
  response: string;
  fee_used: boolean;
  response_type: string;
  latency_ms: number;
  trust_assessment: unknown;
  blocks?: unknown[];
}

export const chatApi = {
  listThreads:  () => api.get<ThreadSummary[]>('/api/v2/chat/thread'),
  createThread: (title?: string) =>
    api.post<ThreadSummary>('/api/v2/chat/thread', { title: title ?? null }),
  getThread:    (threadId: string) =>
    api.get<{
      thread_id: string; title: string | null; thread_type: string; status: string;
      context_summary: string | null; messages: MessageResponse[];
      last_active_at: string; created_at: string;
    }>(`/api/v2/chat/thread/${threadId}`),
  archiveThread: (threadId: string) => api.delete(`/api/v2/chat/thread/${threadId}`),
  renameThread:  (threadId: string, title: string) =>
    api.patch(`/api/v2/chat/thread/${threadId}`, { title }),
  sendMessage:   (content: string, threadId?: string) =>
    api.post<SendMessageResponse>('/api/v2/chat/message', {
      content, thread_id: threadId ?? null,
    }),
  editMessage:   (messageId: string, content: string) =>
    api.patch<SendMessageResponse>(`/api/v2/chat/message/${messageId}`, { content }),
  regenerate:    (threadId: string) =>
    api.post<SendMessageResponse>(`/api/v2/chat/thread/${threadId}/regenerate`),
  search:        (q: string) =>
    api.get<{ results: unknown[] }>('/api/v2/chat/search', { q }),
};

// -- TRANSACTIONS (real ledger, core/api personal_transactions) -
export const transactionsApi = {
  list:    () => api.get<unknown[]>('/api/v2/me/transactions'),
  create:  (fields: Record<string, any>) => api.post('/api/v2/me/transactions', fields),
  summary: () => api.get<Record<string, any>>('/api/v2/me/transactions/summary'),
};

// -- MEMORY / PERSONALIZATION ----------------------------------
export const memoryApi = {
  get:    () => api.get<Record<string, any>>('/api/v2/me/memory'),
  update: (fields: Record<string, any>) => api.patch('/api/v2/me/memory', fields),
  clear:  () => api.delete('/api/v2/me/memory'),
};

// -- SESSIONS / SECURITY ----------------------------------------
export const sessionsApi = {
  list:   () => api.get<unknown[]>('/api/v2/me/sessions'),
  revoke: (sessionId: string) => api.delete(`/api/v2/me/sessions/${sessionId}`),
};

export const passkeysApi = {
  list:   () => api.get<unknown[]>('/api/v2/me/passkeys'),
  delete: (createdAtIso: string) => api.delete(`/api/v2/me/passkeys/${createdAtIso}`),
  registerStart:    (phone: string, name?: string) =>
    api.post<Record<string, any>>('/api/v2/auth/passkey/register/start', { phone, name }),
  registerComplete: (phone: string, regData: unknown) =>
    api.post<{ token: string }>('/api/v2/auth/passkey/register/complete', { phone, reg_data: regData }),
};

// -- NOTIFICATIONS ------------------------------------------------
export const notificationsApi = {
  getPrefs: () => api.get<Record<string, any>>('/api/v2/me/notification-prefs'),
  setPref:  (channelType: string, eventType: string, enabled: boolean) =>
    api.put<void>('/api/v2/me/notification-prefs', {
      channel_type: channelType, event_type: eventType, enabled,
    }),
  list:        () => api.get<unknown[]>('/api/v2/notification-center'),
  unreadCount: () => api.get<{ count: number }>('/api/v2/notification-center/unread-count'),
  markRead:    (id: string) => api.post(`/api/v2/notification-center/${id}/read`),
  markAllRead: () => api.post('/api/v2/notification-center/read-all'),
};

// -- MARKETS / CURRENCY (unchanged real endpoints) ---------------
export const marketsApi = {
  prices:    (symbol: string, timeframe = '1d') =>
    api.get<any>(`/api/v2/markets/prices/${symbol}`, { timeframe }),
  technical: (symbol: string, timeframe = '1d') =>
    api.get<any>(`/api/v2/markets/technical/${symbol}`, { timeframe }),
  news:      (query: string) =>
    api.get<any>('/api/v2/markets/news', { query }),
};

export const currencyApi = {
  convert: (amount: number, fromCcy: string, toCcy: string) =>
    api.post<{ result: number; rate: number }>('/api/v2/currency/convert', {
      amount, from_ccy: fromCcy, to_ccy: toCcy,
    }),
  rates: (base = 'KES') =>
    api.get<{ rates: Record<string, number> }>('/api/v2/currency/rates', { base }),
};
