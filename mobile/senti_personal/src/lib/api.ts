// mobile/senti_personal/src/lib/api.ts
// Replace all setTimeout mocks with real fetch calls

const BASE_URL = process.env.EXPO_PUBLIC_API_URL
  || 'https://api.senti.ai';  // override in .env.local for dev

import AsyncStorage from '@react-native-async-storage/async-storage';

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

  const resp = await fetch(url, {
    method,
    headers,
    body: body ? JSON.stringify(body) : undefined,
  });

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
  get:   <T>(path: string, params?: Record<string, string>) =>
    request<T>('GET', path, undefined, params),
  post:  <T>(path: string, body?: any) => request<T>('POST', path, body),
  patch: <T>(path: string, body?: any) => request<T>('PATCH', path, body),
};

// -- AUTH -----------------------------------------------------
export const authApi = {
  login:    (email: string, password: string) =>
    api.post<{ access_token: string; user: any }>('/api/v2/auth/login', { email, password }),
  verifyMfa:(token: string, code: string) =>
    api.post<{ access_token: string }>('/api/v2/auth/mfa/verify', { token, code }),
  me:       () => api.get<any>('/api/v2/auth/me'),
  logout:   () => api.post('/api/v2/auth/logout'),
  refresh:  (refresh_token: string) =>
    api.post<{ access_token: string }>('/api/v2/auth/refresh', { refresh_token }),
};

// -- CHAT -----------------------------------------------------
export const chatApi = {
  sendMessage: (message: string, session_id?: string) =>
    api.post<{ response: string; session_id: string }>('/api/v2/chat/message', {
      message, session_id, context: 'personal',
    }),
  getHistory:  (session_id: string) =>
    api.get<{ messages: any[] }>('/api/v2/chat/history', { session_id }),
};

// -- MARKETS --------------------------------------------------
export const marketsApi = {
  prices:    (symbol: string, timeframe = '1d') =>
    api.get<any>(`/api/v2/markets/prices/${symbol}`, { timeframe }),
  technical: (symbol: string, timeframe = '1d') =>
    api.get<any>(`/api/v2/markets/technical/${symbol}`, { timeframe }),
  news:      (query: string) =>
    api.get<any>('/api/v2/markets/news', { query }),
};

// -- CURRENCY -------------------------------------------------
export const currencyApi = {
  convert: (from: string, to: string, amount: number) =>
    api.post<{ result: number; rate: number }>('/api/v2/currency/convert', { from, to, amount }),
  rates:   (base = 'KES') =>
    api.get<{ rates: Record<string, number> }>('/api/v2/currency/rates', { base }),
};

// -- SUBSCRIPTIONS ---------------------------------------------
export const subscriptionApi = {
  status:  () => api.get<any>('/api/v2/subscriptions/status'),
  upgrade: (tier: string, payment_method: string) =>
    api.post<any>('/api/v2/subscriptions/upgrade', { tier, payment_method }),
};
